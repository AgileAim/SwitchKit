use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 兼容 v1 `/api/plans` 的方案槽位摘要。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanSlot {
    pub file: String,
    pub project: String,
    pub site: String,
    pub updated: String,
    pub devices: usize,
    pub vlans: usize,
    pub is_example: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanListResponse {
    pub ok: bool,
    pub files: Vec<String>,
    pub slots: Vec<PlanSlot>,
}

/// 兼容 v1 的规划文件模型：保留所有未知扩展字段，避免 v1/v2 双向编辑丢失数据。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanDocument {
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub site: String,
    #[serde(default)]
    pub updated: String,
    #[serde(default)]
    pub management_vlan: Option<u16>,
    #[serde(default)]
    pub vlans: Vec<Value>,
    #[serde(default)]
    pub monitoring: Option<Value>,
    #[serde(default)]
    pub devices: Vec<Value>,
    #[serde(default)]
    pub links: Vec<Value>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// 将调用方传入的相对文件名规范化为 `plans/<subpath>.json` 形式并严格防路径穿越。
pub fn resolve_safe_plan_path(plans_dir: &Path, input: &str) -> Result<(String, PathBuf), String> {
    let normalized = input.trim().replace('\\', "/");
    if normalized.is_empty() {
        return Err("方案文件名不能为空".into());
    }
    if normalized.starts_with('/') || normalized.contains(':') {
        return Err("禁止使用绝对路径或盘符路径".into());
    }

    let stripped = normalized.strip_prefix("plans/").unwrap_or(&normalized);
    if stripped.is_empty() {
        return Err("方案文件名不能为空".into());
    }

    let rel_path = Path::new(stripped);
    let mut clean_parts = Vec::new();
    for comp in rel_path.components() {
        match comp {
            Component::Normal(s) => {
                let part = s.to_string_lossy();
                if part.is_empty() || part == "." || part == ".." {
                    return Err("检测到非法路径段".into());
                }
                clean_parts.push(part.into_owned());
            }
            _ => return Err("禁止使用路径穿越字符（如 ..）".into()),
        }
    }

    if clean_parts.is_empty() {
        return Err("方案文件名无效".into());
    }

    let clean_rel_sub = clean_parts.join("/");
    if !clean_rel_sub.to_ascii_lowercase().ends_with(".json") {
        return Err("方案文件必须以 .json 结尾".into());
    }

    let full_path = clean_parts.iter().fold(plans_dir.to_path_buf(), |acc, p| acc.join(p));
    let api_rel = format!("plans/{clean_rel_sub}");

    Ok((api_rel, full_path))
}

fn is_example_file(api_rel: &str) -> bool {
    api_rel.replace('\\', "/").to_ascii_lowercase().ends_with("plan.example.json")
}

fn collect_json_files(root: &Path, cur: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(cur) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_json_files(root, &p, out);
        } else if p
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("json"))
            .unwrap_or(false)
        {
            out.push(p);
        }
    }
}

pub fn list_plans(plans_dir: &Path) -> PlanListResponse {
    if !plans_dir.is_dir() {
        return PlanListResponse {
            ok: true,
            files: Vec::new(),
            slots: Vec::new(),
        };
    }

    let mut found = Vec::new();
    collect_json_files(plans_dir, plans_dir, &mut found);
    found.sort();

    let mut files = Vec::new();
    let mut slots = Vec::new();

    for abs in found {
        let Ok(rel) = abs.strip_prefix(plans_dir) else {
            continue;
        };
        let rel_str = rel
            .components()
            .filter_map(|c| match c {
                Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("/");
        let api_rel = format!("plans/{rel_str}");

        let fallback_name = abs
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("plan")
            .to_string();

        let mut slot = PlanSlot {
            file: api_rel.clone(),
            project: fallback_name,
            site: String::new(),
            updated: String::new(),
            devices: 0,
            vlans: 0,
            is_example: is_example_file(&api_rel),
        };

        if let Ok(text) = fs::read_to_string(&abs) {
            if let Ok(doc) = serde_json::from_str::<PlanDocument>(&text) {
                if !doc.project.is_empty() {
                    slot.project = doc.project;
                }
                slot.site = doc.site;
                slot.updated = doc.updated;
                slot.devices = doc.devices.len();
                slot.vlans = doc.vlans.len();
            }
        }

        files.push(api_rel);
        slots.push(slot);
    }

    PlanListResponse {
        ok: true,
        files,
        slots,
    }
}

pub fn read_plan(plans_dir: &Path, rel: &str) -> Result<(String, String, PlanDocument), String> {
    let (api_rel, path) = resolve_safe_plan_path(plans_dir, rel)?;
    let text = fs::read_to_string(&path).map_err(|e| format!("读取方案 {api_rel} 失败: {e}"))?;
    let doc: PlanDocument =
        serde_json::from_str(&text).map_err(|e| format!("方案 {api_rel} 不是合法规划 JSON: {e}"))?;
    Ok((api_rel, text, doc))
}

pub fn save_plan(plans_dir: &Path, rel: &str, text: &str) -> Result<String, String> {
    let (api_rel, path) = resolve_safe_plan_path(plans_dir, rel)?;
    let value: Value = serde_json::from_str(text).map_err(|e| format!("无效 JSON 内容: {e}"))?;
    if !value.is_object() {
        return Err("规划 JSON 顶层必须是对象".into());
    }
    // 校验可兼容解析为 PlanDocument，但不重写原文本中的字段顺序或扩展键
    let _: PlanDocument =
        serde_json::from_value(value).map_err(|e| format!("规划结构校验失败: {e}"))?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
    }
    fs::write(&path, text.as_bytes()).map_err(|e| format!("写入方案 {api_rel} 失败: {e}"))?;
    Ok(api_rel)
}

pub fn delete_plan(plans_dir: &Path, rel: &str) -> Result<String, String> {
    let (api_rel, path) = resolve_safe_plan_path(plans_dir, rel)?;
    if is_example_file(&api_rel) {
        return Err("示例模板受保护，不可删除".into());
    }
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("删除方案 {api_rel} 失败: {e}"))?;
    }
    Ok(api_rel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_plans_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("switchkit_plans_test_{tag}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn read_example_plan_and_preserve_extra_v1_fields() {
        let dir = make_temp_plans_dir("roundtrip");
        let sample = r#"{
            "project": "测试园区",
            "site": "B栋弱电间",
            "updated": "2027-01-01",
            "management_vlan": 99,
            "vlans": [{ "id": 10, "name": "OFFICE" }],
            "devices": [{ "id": "sw1", "hostname": "SW1", "vendor": "huawei_vrp" }],
            "links": [],
            "custom_v1_extension": { "note": "must survive" }
        }"#;

        let saved = save_plan(&dir, "site_b.json", sample).expect("save ok");
        assert_eq!(saved, "plans/site_b.json");

        let (rel, _raw, doc) = read_plan(&dir, "plans/site_b.json").expect("read ok");
        assert_eq!(rel, "plans/site_b.json");
        assert_eq!(doc.project, "测试园区");
        assert_eq!(doc.management_vlan, Some(99));
        assert_eq!(doc.vlans.len(), 1);
        assert_eq!(doc.devices.len(), 1);
        assert_eq!(
            doc.extra["custom_v1_extension"]["note"],
            Value::String("must survive".into())
        );

        let list = list_plans(&dir);
        assert!(list.ok);
        assert_eq!(list.files, vec!["plans/site_b.json"]);
        assert_eq!(list.slots[0].devices, 1);
        assert!(!list.slots[0].is_example);

        delete_plan(&dir, "plans/site_b.json").expect("delete ok");
        assert!(list_plans(&dir).files.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn block_path_traversal_and_protect_example() {
        let dir = make_temp_plans_dir("security");
        assert!(resolve_safe_plan_path(&dir, "../evil.json").is_err());
        assert!(resolve_safe_plan_path(&dir, "plans/../../evil.json").is_err());
        assert!(resolve_safe_plan_path(&dir, "C:/Windows/win.json").is_err());
        assert!(resolve_safe_plan_path(&dir, "notes.txt").is_err());

        let ex = save_plan(&dir, "plan.example.json", r#"{"project":"示例"}"#).expect("save ex");
        assert_eq!(ex, "plans/plan.example.json");
        assert!(delete_plan(&dir, "plans/plan.example.json").is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn repo_example_plan_parses_cleanly() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .join("plans");
        let list = list_plans(&dir);
        assert!(list.files.iter().any(|f| f == "plans/plan.example.json"));
        let (_rel, _raw, doc) = read_plan(&dir, "plans/plan.example.json").expect("parse example");
        assert_eq!(doc.management_vlan, Some(99));
        assert!(doc.devices.len() >= 3);
        assert!(doc.vlans.len() >= 4);
    }
}
