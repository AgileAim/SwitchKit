//! 设备配置文本（.cfg / .txt）导入导出：
//! - 导入本地交换机配置文件，保存为「安全下发与 Diff」基线快照（回传与最近快照的 Diff 预览）；
//! - 将当前采集的设备配置或生成的命令脚本一键导出为 .cfg / .txt（文件名带设备名与时间戳）。

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::ops::diff::{compute_diff, list_backups, resolve_safe_backup_path};
use crate::ops::{format_timestamps, sanitize_file_component, url_encode_component};
use crate::paths;

const MAX_CONFIG_BYTES: usize = 4 * 1024 * 1024;

fn de_text<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(deserializer)?;
    Ok(v.and_then(|val| match val {
        Value::String(s) => Some(s),
        _ => None,
    })
    .unwrap_or_default())
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DeviceConfigImportRequest {
    #[serde(default, alias = "deviceName", deserialize_with = "de_text")]
    pub device_name: String,
    #[serde(default, alias = "fileName", deserialize_with = "de_text")]
    pub file_name: String,
    #[serde(default, deserialize_with = "de_text")]
    pub content: String,
    #[serde(default, deserialize_with = "de_text")]
    pub ext: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DeviceConfigExportRequest {
    #[serde(default, alias = "deviceName", deserialize_with = "de_text")]
    pub device_name: String,
    #[serde(default, deserialize_with = "de_text")]
    pub content: String,
    #[serde(default, deserialize_with = "de_text")]
    pub ext: String,
    #[serde(default, alias = "sourceLabel", deserialize_with = "de_text")]
    pub source_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceConfigImportResponse {
    pub ok: bool,
    pub baseline_file: String,
    pub file_name: String,
    pub device_name: String,
    pub chars: usize,
    pub lines: usize,
    pub size_bytes: usize,
    pub diff: Option<Value>,
    pub diff_summary: String,
    pub backups_count: usize,
    pub lang: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceConfigExportResponse {
    pub ok: bool,
    pub file_name: String,
    pub rel_path: String,
    pub size_bytes: u64,
    pub download_url: String,
    pub content: String,
    pub device_name: String,
    pub ext: String,
}

fn normalize_ext(raw: &str) -> String {
    match raw.trim().trim_start_matches('.').to_ascii_lowercase().as_str() {
        "txt" => "txt".to_string(),
        _ => "cfg".to_string(),
    }
}

fn normalize_device_tag(raw: &str, file_name: &str) -> String {
    let candidate = if !raw.trim().is_empty() {
        raw.trim()
    } else {
        let base = file_name.trim().rsplit(['/', '\\']).next().unwrap_or("");
        let stem = base.rsplit_once('.').map(|(s, _)| s).unwrap_or(base);
        stem.trim()
    };
    if candidate.is_empty() {
        "device".to_string()
    } else {
        sanitize_file_component(candidate, "device", 48)
    }
}

fn split_lines(content: &str) -> Vec<&str> {
    content.lines().collect()
}

fn timestamp_suffix() -> String {
    let (_, ts) = format_timestamps(std::time::SystemTime::now());
    // 去掉日期中的下划线，得到 20270101_190000 形式
    ts
}

/// 导入本地设备配置文本，落盘为基线快照并和最近一份其他快照做 Diff 预览。
pub fn import_device_config(
    data_dir: &Path,
    req: &DeviceConfigImportRequest,
) -> Result<DeviceConfigImportResponse, String> {
    let content = req.content.replace("\r\n", "\n").replace('\r', "\n");
    let trimmed = content.trim_matches('\n');
    if trimmed.trim().is_empty() {
        return Err("导入失败：配置文件内容为空".to_string());
    }
    if content.len() > MAX_CONFIG_BYTES {
        return Err(format!(
            "导入失败：配置文件超过 {} MB 上限",
            MAX_CONFIG_BYTES / 1024 / 1024
        ));
    }
    // 防二进制/非文本误导入
    if content.contains('\0') {
        return Err("导入失败：检测到二进制内容，请选择纯文本 .cfg / .txt 配置文件".to_string());
    }
    let backups_dir = paths::backups_dir(data_dir);
    fs::create_dir_all(&backups_dir).map_err(|e| format!("创建基线目录失败: {e}"))?;
    let tag = normalize_device_tag(&req.device_name, &req.file_name);
    let ts = timestamp_suffix();
    let mut baseline_name = format!("baseline_{tag}_{ts}.cfg");
    let mut n = 2;
    while backups_dir.join(&baseline_name).exists() {
        baseline_name = format!("baseline_{tag}_{ts}_{n}.cfg");
        n += 1;
    }
    // 在写入新基线之前选择对比对象（list_backups 按时间倒序）：
    // 1) 同设备的历史 baseline_<tag>_*；2) 最近的 *_after.cfg；3) 任意其他快照。
    let existing: Vec<String> = list_backups(&backups_dir)
        .into_iter()
        .map(|b| b.name)
        .filter(|name| name != &baseline_name)
        .collect();
    let same_device_prefix = format!("baseline_{tag}_");
    let same_device_baseline = existing
        .iter()
        .find(|n| n.starts_with(&same_device_prefix))
        .cloned();
    let compare_target = same_device_baseline.clone().or_else(|| {
        existing
            .iter()
            .find(|n| n.to_ascii_lowercase().ends_with("_after.cfg"))
            .cloned()
            .or_else(|| existing.first().cloned())
    });

    let path = resolve_safe_backup_path(&backups_dir, &baseline_name)?;
    fs::write(&path, content.as_bytes()).map_err(|e| format!("写入基线快照失败: {e}"))?;

    let mut diff_value: Option<Value> = None;
    let mut diff_summary = String::new();
    let lang = "zh-CN".to_string();
    if let Some(target_name) = compare_target {
        if let Ok(target_path) = resolve_safe_backup_path(&backups_dir, &target_name) {
            if let Ok(target_text) = fs::read_to_string(&target_path) {
                // 同设备历史基线：旧基线 -> 新导入（按时间顺序展示新增）；否则：导入基线 -> 设备快照
                let report = if same_device_baseline.is_some() {
                    compute_diff(&target_text, &content)
                } else {
                    compute_diff(&content, &target_text)
                };
                diff_summary = format!(
                    "基线与 {} 对比：+{} 新增 / -{} 移除 / {} 未变",
                    target_name, report.stats.added, report.stats.removed, report.stats.unchanged
                );
                diff_value = serde_json::to_value(json!({
                    "ok": true,
                    "baseline_file": baseline_name,
                    "compared_file": target_name,
                    "stats": report.stats,
                    "lines": report.lines,
                    "unified": report.unified,
                }))
                .ok();
            }
        }
    } else {
        diff_summary = "已保存为 Diff 基线；暂无可对比的历史快照".to_string();
    }

    Ok(DeviceConfigImportResponse {
        ok: true,
        baseline_file: baseline_name.clone(),
        file_name: baseline_name,
        device_name: tag,
        chars: content.chars().count(),
        lines: split_lines(&content).len(),
        size_bytes: content.len(),
        diff: diff_value,
        diff_summary,
        backups_count: list_backups(&backups_dir).len(),
        lang,
    })
}

/// 将当前采集的设备配置或生成的命令脚本导出为 .cfg / .txt 文件。
pub fn export_device_config(
    data_dir: &Path,
    req: &DeviceConfigExportRequest,
) -> Result<DeviceConfigExportResponse, String> {
    let content = req.content.replace("\r\n", "\n");
    if content.trim().is_empty() {
        return Err("导出失败：没有可导出的配置或命令内容".to_string());
    }
    if content.len() > MAX_CONFIG_BYTES {
        return Err(format!(
            "导出失败：内容超过 {} MB 上限",
            MAX_CONFIG_BYTES / 1024 / 1024
        ));
    }
    if content.contains('\0') {
        return Err("导出失败：内容包含非法空字节".to_string());
    }
    let ext = normalize_ext(&req.ext);
    let tag = normalize_device_tag(&req.device_name, "");
    let ts = timestamp_suffix();
    let out_dir = paths::output_dir(data_dir).join("config");
    fs::create_dir_all(&out_dir).map_err(|e| format!("创建配置导出目录失败: {e}"))?;
    let mut file_name = format!("{tag}_{ts}.{ext}");
    let mut n = 2;
    while out_dir.join(&file_name).exists() {
        file_name = format!("{tag}_{ts}_{n}.{ext}");
        n += 1;
    }
    fs::write(out_dir.join(&file_name), content.as_bytes())
        .map_err(|e| format!("写入导出文件失败: {e}"))?;
    let rel_path = format!("output/config/{file_name}");
    Ok(DeviceConfigExportResponse {
        ok: true,
        download_url: format!(
            "/api/download?kind=config&file={}",
            url_encode_component(&file_name)
        ),
        size_bytes: content.len() as u64,
        content,
        file_name,
        device_name: tag,
        ext,
        rel_path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("switchkit_devcfg_test_{tag}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn import_device_config_saves_baseline_and_computes_diff_against_latest_after() {
        let dir = temp_dir("import");
        let backups = paths::backups_dir(&dir);
        fs::create_dir_all(&backups).unwrap();
        fs::write(backups.join("huawei_vrp_1000_after.cfg"), "sysname SW1\nvlan 10\nvlan 20\n").unwrap();

        let res = import_device_config(
            &dir,
            &DeviceConfigImportRequest {
                device_name: "核心交换机 SW1".into(),
                file_name: "old.cfg".into(),
                content: "sysname SW1\r\nvlan 10\r\n".into(),
                ext: "cfg".into(),
            },
        )
        .unwrap();
        assert!(res.ok);
        assert!(res.baseline_file.starts_with("baseline_"));
        assert!(res.baseline_file.ends_with(".cfg"));
        assert!(res.baseline_file.contains("SW1"));
        assert_eq!(res.lines, 2);
        let saved = fs::read_to_string(backups.join(&res.baseline_file)).unwrap();
        assert!(saved.contains("vlan 10"));
        let diff = res.diff.expect("diff exists");
        assert_eq!(diff["compared_file"], "huawei_vrp_1000_after.cfg");
        assert_eq!(diff["stats"]["added"], 1);
        assert!(res.diff_summary.contains("huawei_vrp_1000_after.cfg"));
        assert_eq!(list_backups(&backups).len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_device_config_names_file_with_device_and_timestamp() {
        let dir = temp_dir("export");
        let res = export_device_config(
            &dir,
            &DeviceConfigExportRequest {
                device_name: "CORE-SW1".into(),
                content: "system-view\nvlan 200\nquit\n".into(),
                ext: "txt".into(),
                source_label: "命令脚本".into(),
            },
        )
        .unwrap();
        assert!(res.ok);
        assert!(res.file_name.starts_with("CORE-SW1_"));
        assert!(res.file_name.ends_with(".txt"));
        assert!(res.file_name.chars().filter(|c| *c == '_').count() >= 2);
        assert!(res.download_url.starts_with("/api/download?kind=config&file="));
        assert!(dir.join(&res.rel_path).is_file());
        assert_eq!(fs::read_to_string(dir.join(&res.rel_path)).unwrap(), "system-view\nvlan 200\nquit\n");
        // 重复导出不覆盖，自动追加序号
        let res2 = export_device_config(
            &dir,
            &DeviceConfigExportRequest {
                device_name: "CORE-SW1".into(),
                content: "vlan 300\n".into(),
                ext: ".cfg".into(),
                source_label: String::new(),
            },
        )
        .unwrap();
        assert_ne!(res.file_name, res2.file_name);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_and_import_reject_empty_and_binary_content() {
        let dir = temp_dir("reject");
        assert!(export_device_config(
            &dir,
            &DeviceConfigExportRequest {
                device_name: "SW".into(),
                content: "   \n ".into(),
                ext: "cfg".into(),
                source_label: String::new(),
            },
        )
        .is_err());
        assert!(import_device_config(
            &dir,
            &DeviceConfigImportRequest {
                device_name: "SW".into(),
                file_name: "bin.cfg".into(),
                content: "abc\0def".into(),
                ext: "cfg".into(),
            },
        )
        .is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
