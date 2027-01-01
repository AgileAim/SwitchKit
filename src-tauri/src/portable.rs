//! 个人设置脱敏迁移：导出/导入便携设置（界面语言、主题、AI Base URL / 模型名、常用偏好等）。
//!
//! 脱敏红线：
//! - 导出时绝不包含任何真实 API Key、SSH 密码或私钥（统一省略 api_key 字段）；
//! - 导入时若导入文件中的密钥字段为空 / 缺失，保留本地已有密钥，绝不清空或误覆盖。

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::ai::{self, load_store, AiConfigStore, AiProfile};
use crate::paths;

pub const PORTABLE_SCHEMA: &str = "switchkit.portable-settings";
pub const PORTABLE_VERSION: u32 = 1;
pub const REDACTED_FIELDS: &[&str] = &["API Key", "SSH password", "private key"];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PortableUi {
    #[serde(default, alias = "lang", deserialize_with = "de_text")]
    pub lang: String,
    #[serde(default, alias = "theme", deserialize_with = "de_text")]
    pub theme: String,
    #[serde(default, alias = "logHighlight", deserialize_with = "de_opt_bool")]
    pub log_highlight: Option<bool>,
    #[serde(default, alias = "customSnippets")]
    pub custom_snippets: Value,
    #[serde(default, alias = "handoverMeta")]
    pub handover_meta: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PortableProfile {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default, alias = "baseUrl")]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default, alias = "timeoutSec")]
    pub timeout_sec: Option<u64>,
    #[serde(default, alias = "allowEmptyKey")]
    pub allow_empty_key: Option<bool>,
    /// 导出时永远为 None（序列化时跳过）；导入时若为 None 或空字符串，保留本地已有密钥。
    #[serde(default, alias = "apiKey", skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PortableUpdate {
    #[serde(default)]
    pub source: String,
    #[serde(default, alias = "customMirrorPrefix")]
    pub custom_mirror_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableSettingsFile {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default, alias = "exportedAt")]
    pub exported_at: String,
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub ui: PortableUi,
    #[serde(default, alias = "activeProfile")]
    pub active_profile: String,
    #[serde(default)]
    pub profiles: Vec<PortableProfile>,
    #[serde(default)]
    pub update: PortableUpdate,
    #[serde(default, alias = "redactedFields")]
    pub redacted_fields: Vec<String>,
}

fn de_text<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(deserializer)?;
    Ok(v.and_then(|val| val.as_str().map(|s| s.to_string())).unwrap_or_default())
}

fn de_opt_bool<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(deserializer)?;
    Ok(v.and_then(|val| val.as_bool()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableUiPatch {
    #[serde(default)]
    pub lang: String,
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub log_highlight: Option<bool>,
    #[serde(default)]
    pub custom_snippets: Value,
    #[serde(default)]
    pub handover_meta: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct PortableExportResponse {
    pub ok: bool,
    pub file_name: String,
    pub rel_path: String,
    pub size_bytes: u64,
    pub download_url: String,
    pub content: String,
    pub profile_count: usize,
    pub redacted_fields: Vec<String>,
    pub ui: PortableUiPatch,
}

fn sanitize_ui(ui: &PortableUi) -> PortableUiPatch {
    let lang = match ui.lang.trim() {
        "en" => "en".to_string(),
        "zh-CN" | "zh" | "zh_cn" => "zh-CN".to_string(),
        _ => String::new(),
    };
    let theme = match ui.theme.trim() {
        "system" | "light" | "dark" => ui.theme.trim().to_string(),
        _ => String::new(),
    };
    // 自定义片段仅保留 { 厂商: [ { label, command } ] } 纯文本
    let mut snippets = Map::new();
    if let Some(obj) = ui.custom_snippets.as_object() {
        for (vendor, list) in obj {
            let Some(arr) = list.as_array() else { continue };
            let cleaned: Vec<Value> = arr
                .iter()
                .filter_map(|item| {
                    let label = item.get("label")?.as_str()?.trim();
                    let command = item.get("command")?.as_str()?.trim();
                    if label.is_empty() || command.is_empty() {
                        return None;
                    }
                    Some(json!({ "label": label, "command": command }))
                })
                .take(200)
                .collect();
            if !cleaned.is_empty() {
                snippets.insert(vendor.clone(), Value::Array(cleaned));
            }
        }
    }
    // 交付元数据仅保留白名单字段
    let mut meta = Map::new();
    if let Some(obj) = ui.handover_meta.as_object() {
        for key in [
            "project_name",
            "report_header",
            "client_name",
            "contractor_name",
            "operator",
            "acceptance_date",
            "notes",
        ] {
            if let Some(v) = obj.get(key).and_then(|v| v.as_str()) {
                meta.insert(key.to_string(), json!(v.chars().take(2000).collect::<String>()));
            }
        }
        if let Some(v) = obj.get("show_footer_brand").and_then(|v| v.as_bool()) {
            meta.insert("show_footer_brand".to_string(), json!(v));
        }
    }
    PortableUiPatch {
        lang,
        theme,
        log_highlight: ui.log_highlight,
        custom_snippets: Value::Object(snippets),
        handover_meta: Value::Object(meta),
    }
}

fn now_timestamp() -> String {
    let (date, _) = crate::ops::format_timestamps(std::time::SystemTime::now());
    date
}

/// 导出便携设置 JSON：只包含非敏感字段，api_key 一律省略。
pub fn export_portable_settings(
    data_dir: &Path,
    ui: &PortableUi,
) -> Result<PortableExportResponse, String> {
    let store: AiConfigStore = load_store(data_dir);
    let profiles: Vec<PortableProfile> = store
        .profiles
        .iter()
        .map(|p| PortableProfile {
            id: p.id.clone(),
            name: p.name.clone(),
            provider: p.provider.clone(),
            base_url: p.base_url.clone(),
            model: p.model.clone(),
            timeout_sec: Some(p.timeout_sec),
            allow_empty_key: Some(p.allow_empty_key),
            api_key: None,
        })
        .collect();
    let ui_patch = sanitize_ui(ui);
    let file = PortableSettingsFile {
        schema: PORTABLE_SCHEMA.to_string(),
        version: PORTABLE_VERSION,
        exported_at: now_timestamp(),
        app: "SwitchKit".to_string(),
        ui: PortableUi {
            lang: ui_patch.lang.clone(),
            theme: ui_patch.theme.clone(),
            log_highlight: ui_patch.log_highlight,
            custom_snippets: ui_patch.custom_snippets.clone(),
            handover_meta: ui_patch.handover_meta.clone(),
        },
        active_profile: store.active_profile.clone(),
        profiles,
        update: PortableUpdate {
            source: store.update.source.clone(),
            custom_mirror_prefix: store.update.custom_mirror_prefix.clone(),
        },
        redacted_fields: REDACTED_FIELDS.iter().map(|s| s.to_string()).collect(),
    };
    let content = serde_json::to_string_pretty(&file)
        .map_err(|e| format!("序列化便携设置失败: {e}"))?;
    // 二次兜底：即使未来有人误填密钥，也确保导出文本不含非空 api_key 字段
    let mut guard: Value = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    if let Some(arr) = guard.get_mut("profiles").and_then(|v| v.as_array_mut()) {
        for p in arr {
            if let Some(obj) = p.as_object_mut() {
                obj.remove("api_key");
            }
        }
    }
    let content = serde_json::to_string_pretty(&guard).map_err(|e| e.to_string())?;

    let out_dir = paths::output_dir(data_dir).join("portable");
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("创建便携设置输出目录失败: {e}"))?;
    let (_, ts) = crate::ops::format_timestamps(std::time::SystemTime::now());
    let file_name = format!("SwitchKit-Settings-{ts}.json");
    std::fs::write(out_dir.join(&file_name), content.as_bytes())
        .map_err(|e| format!("写入便携设置文件失败: {e}"))?;
    Ok(PortableExportResponse {
        ok: true,
        size_bytes: content.len() as u64,
        rel_path: format!("output/portable/{file_name}"),
        download_url: format!(
            "/api/download?kind=portable&file={}",
            crate::ops::url_encode_component(&file_name)
        ),
        file_name,
        content,
        profile_count: file.profiles.len(),
        redacted_fields: file.redacted_fields.clone(),
        ui: ui_patch,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PortableImportRequest {
    #[serde(default)]
    pub settings: Option<Value>,
    #[serde(default)]
    pub raw: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PortableImportApplied {
    pub ui: PortableUiPatch,
    pub profiles_added: usize,
    pub profiles_updated: usize,
    pub keys_preserved: usize,
    pub keys_imported: usize,
    pub active_profile: String,
    pub update_source: String,
    pub update_mirror: String,
}

fn parse_portable(req: &PortableImportRequest) -> Result<PortableSettingsFile, String> {
    let value: Value = if let Some(v) = &req.settings {
        v.clone()
    } else if let Some(raw) = &req.raw {
        serde_json::from_str(raw).map_err(|e| format!("导入内容不是合法 JSON: {e}"))?
    } else {
        return Err("缺少 settings 内容".to_string());
    };
    if !value.is_object() {
        return Err("便携设置 JSON 顶层必须是对象".to_string());
    }
    let obj = value.as_object().unwrap();
    // 兼容直接导入顶层就是设置的 JSON
    let inner = obj.get("settings").cloned().unwrap_or(Value::Object(obj.clone()));
    let file: PortableSettingsFile = serde_json::from_value(inner)
        .map_err(|e| format!("便携设置结构无效: {e}"))?;
    if !file.schema.is_empty() && file.schema != PORTABLE_SCHEMA {
        return Err(format!(
            "不支持的便携设置 schema: {}（期望 {}）",
            file.schema, PORTABLE_SCHEMA
        ));
    }
    if file.version > PORTABLE_VERSION {
        return Err(format!(
            "便携设置版本过新: {}（当前支持 v{}）",
            file.version, PORTABLE_VERSION
        ));
    }
    let mut seen_ids = std::collections::HashSet::new();
    for p in &file.profiles {
        let id = p.id.trim();
        if id.is_empty() {
            return Err("导入的模型配置缺少 id".to_string());
        }
        if id.len() > 64 {
            return Err(format!("模型配置 id 过长: {id}"));
        }
        if !seen_ids.insert(id.to_string()) {
            return Err(format!("导入的模型配置 id 重复: {id}"));
        }
    }
    Ok(file)
}

/// 应用便携设置导入：空密钥保留本地已有密钥，不覆盖本地密钥。
pub fn import_portable_settings(
    data_dir: &Path,
    req: &PortableImportRequest,
) -> Result<(PortableImportApplied, PortableSettingsFile), String> {
    let file = parse_portable(req)?;
    let mut store = load_store(data_dir);
    let mut added = 0usize;
    let mut updated = 0usize;
    let mut preserved = 0usize;
    let mut imported_keys = 0usize;

    for pp in &file.profiles {
        let incoming_key = pp.api_key.as_deref().unwrap_or("").trim().to_string();
        let existing_idx = store.profiles.iter().position(|p| p.id == pp.id);
        match existing_idx {
            Some(idx) => {
                let existing_key = store.profiles[idx].api_key.clone();
                let final_key = if incoming_key.is_empty() {
                    preserved += 1;
                    existing_key
                } else {
                    imported_keys += 1;
                    incoming_key
                };
                let timeout = pp
                    .timeout_sec
                    .unwrap_or(store.profiles[idx].timeout_sec)
                    .clamp(3, 300);
                let allow_empty = pp
                    .allow_empty_key
                    .unwrap_or(store.profiles[idx].allow_empty_key);
                store.profiles[idx] = AiProfile {
                    id: pp.id.clone(),
                    name: if pp.name.trim().is_empty() {
                        store.profiles[idx].name.clone()
                    } else {
                        pp.name.trim().to_string()
                    },
                    provider: if pp.provider.trim().is_empty() {
                        store.profiles[idx].provider.clone()
                    } else {
                        pp.provider.trim().to_string()
                    },
                    base_url: pp
                        .base_url
                        .trim()
                        .trim_end_matches('/')
                        .to_string(),
                    model: if pp.model.trim().is_empty() {
                        store.profiles[idx].model.clone()
                    } else {
                        pp.model.trim().to_string()
                    },
                    api_key: final_key,
                    timeout_sec: timeout,
                    allow_empty_key: allow_empty,
                };
                updated += 1;
            }
            None => {
                let final_key = if incoming_key.is_empty() {
                    preserved += 1;
                    String::new()
                } else {
                    imported_keys += 1;
                    incoming_key
                };
                store.profiles.push(AiProfile {
                    id: pp.id.clone(),
                    name: if pp.name.trim().is_empty() {
                        pp.id.clone()
                    } else {
                        pp.name.trim().to_string()
                    },
                    provider: if pp.provider.trim().is_empty() {
                        "custom".to_string()
                    } else {
                        pp.provider.trim().to_string()
                    },
                    base_url: pp.base_url.trim().trim_end_matches('/').to_string(),
                    model: if pp.model.trim().is_empty() {
                        "custom-model".to_string()
                    } else {
                        pp.model.trim().to_string()
                    },
                    api_key: final_key,
                    timeout_sec: pp.timeout_sec.unwrap_or(30).clamp(3, 300),
                    allow_empty_key: pp.allow_empty_key.unwrap_or(false),
                });
                added += 1;
            }
        }
    }

    let active_req = file.active_profile.trim();
    if !active_req.is_empty() && store.profiles.iter().any(|p| p.id == active_req) {
        store.active_profile = active_req.to_string();
    } else if store.active_profile.is_empty()
        || !store.profiles.iter().any(|p| p.id == store.active_profile)
    {
        store.active_profile = store.profiles.first().map(|p| p.id.clone()).unwrap_or_default();
    }

    let mut update_source = store.update.source.clone();
    let mut update_mirror = store.update.custom_mirror_prefix.clone();
    if !file.update.source.trim().is_empty() {
        let low = file.update.source.trim().to_ascii_lowercase();
        if !matches!(low.as_str(), "auto" | "github" | "custom") {
            return Err(format!("不支持的更新源类型: {}", file.update.source));
        }
        update_source = low;
    }
    let mirror = file.update.custom_mirror_prefix.trim().to_string();
    if !mirror.is_empty() && !mirror.starts_with("https://") && !mirror.starts_with("http://") {
        return Err("自定义加速前缀必须以 https:// 或 http:// 开头".to_string());
    }
    if file.update.custom_mirror_prefix.trim() != "" || !file.update.source.trim().is_empty() {
        update_mirror = mirror;
    }
    store.update = ai::UpdateSettings {
        source: update_source.clone(),
        custom_mirror_prefix: update_mirror.clone(),
    };

    // 仅当导入文件确实包含可写入内容时落盘 config.toml
    let has_ai_payload = !file.profiles.is_empty()
        || !file.active_profile.trim().is_empty()
        || !file.update.source.trim().is_empty()
        || !file.update.custom_mirror_prefix.trim().is_empty();
    if has_ai_payload {
        ai::normalize_active(&mut store);
        ai::save_store(data_dir, &store)?;
    }

    let ui_patch = sanitize_ui(&file.ui);
    Ok((
        PortableImportApplied {
            ui: ui_patch,
            profiles_added: added,
            profiles_updated: updated,
            keys_preserved: preserved,
            keys_imported: imported_keys,
            active_profile: store.active_profile.clone(),
            update_source,
            update_mirror,
        },
        file,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{apply_settings, AiProfileInput, SettingsAiRequest};
    use std::fs as stdfs;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("switchkit_portable_test_{tag}_{nanos}"));
        stdfs::create_dir_all(&dir).unwrap();
        dir
    }

    fn ui_sample() -> PortableUi {
        PortableUi {
            lang: "en".into(),
            theme: "dark".into(),
            log_highlight: Some(false),
            custom_snippets: json!({
                "huawei_vrp": [
                    { "label": "查电源", "command": "display power" },
                    { "label": "", "command": "ignored" }
                ]
            }),
            handover_meta: json!({ "client_name": "某物业", "show_footer_brand": false, "evil": "drop" }),
        }
    }

    #[test]
    fn export_never_contains_secrets_and_import_preserves_local_keys() {
        let dir = temp_dir("redact");
        let secret = "PORTABLE_TEST_SECRET_VALUE_9876";
        let resp = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("upsert".into()),
                active_profile: Some("work-a".into()),
                profile: Some(AiProfileInput {
                    id: Some("work-a".into()),
                    name: Some("工作配置".into()),
                    provider: Some("custom".into()),
                    base_url: Some("https://ai.example.invalid/v1".into()),
                    model: Some("demo-model".into()),
                    api_key: Some(secret.into()),
                    timeout_sec: Some(30),
                    allow_empty_key: Some(false),
                    keep_existing_key: None,
                    clear_key: None,
                }),
                profiles: None,
            },
        )
        .unwrap();
        assert!(resp.ok);

        // 导出：绝不含密钥；文件名带时间戳；内容可解析
        let exported = export_portable_settings(&dir, &ui_sample()).unwrap();
        assert!(exported.ok);
        assert!(exported.file_name.starts_with("SwitchKit-Settings-"));
        assert!(exported.file_name.ends_with(".json"));
        assert!(!exported.content.contains(secret));
        assert!(!exported.content.contains("\"api_key\""));
        assert!(!exported.content.contains("\"apiKey\""));
        let parsed: PortableSettingsFile = serde_json::from_str(&exported.content).unwrap();
        assert_eq!(parsed.schema, PORTABLE_SCHEMA);
        assert_eq!(parsed.profiles.len(), 1);
        assert_eq!(parsed.profiles[0].base_url, "https://ai.example.invalid/v1");
        assert!(parsed.profiles[0].api_key.is_none());
        assert_eq!(parsed.ui.lang, "en");
        assert_eq!(parsed.ui.theme, "dark");
        assert_eq!(parsed.ui.log_highlight, Some(false));
        // 白名单过滤
        let meta = exported.ui.handover_meta.as_object().unwrap();
        assert_eq!(meta.get("client_name").unwrap(), "某物业");
        assert!(meta.get("evil").is_none());
        assert!(exported.rel_path.starts_with("output/portable/"));
        assert!(dir.join(&exported.rel_path).is_file());

        // 修改本地配置名/模型后，导入「空密钥」导出文件：密钥必须保留
        apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("upsert".into()),
                active_profile: Some("work-a".into()),
                profile: Some(AiProfileInput {
                    id: Some("work-a".into()),
                    name: Some("本地名字".into()),
                    provider: None,
                    base_url: Some("https://local.example.invalid/v1".into()),
                    model: Some("local-model".into()),
                    api_key: None,
                    timeout_sec: None,
                    allow_empty_key: None,
                    keep_existing_key: Some(true),
                    clear_key: None,
                }),
                profiles: None,
            },
        )
        .unwrap();
        let req = PortableImportRequest {
            settings: Some(serde_json::from_str::<Value>(&exported.content).unwrap()),
            raw: None,
        };
        let (applied, _file) = import_portable_settings(&dir, &req).unwrap();
        assert_eq!(applied.profiles_updated, 1);
        assert_eq!(applied.profiles_added, 0);
        assert_eq!(applied.keys_preserved, 1);
        assert_eq!(applied.keys_imported, 0);
        let store = load_store(&dir);
        let p = store.profiles.iter().find(|p| p.id == "work-a").unwrap();
        assert_eq!(p.api_key, secret, "empty imported key must keep local secret");
        assert_eq!(p.base_url, "https://ai.example.invalid/v1");
        assert_eq!(p.model, "demo-model");
        assert_eq!(applied.ui.theme, "dark");
        assert_eq!(applied.update_source, "auto");
        let _ = stdfs::remove_dir_all(&dir);
    }

    #[test]
    fn import_non_empty_key_overrides_and_new_profile_added() {
        let dir = temp_dir("override");
        let req = PortableImportRequest {
            settings: None,
            raw: Some(
                json!({
                    "schema": PORTABLE_SCHEMA,
                    "version": 1,
                    "ui": { "lang": "zh-CN", "theme": "light" },
                    "active_profile": "p-new",
                    "profiles": [
                        { "id": "p-new", "name": "新配置", "provider": "custom", "base_url": "https://new.example.invalid/v1", "model": "m1", "api_key": "IMPORTED_KEY_XYZ" }
                    ],
                    "update": { "source": "github", "custom_mirror_prefix": "" }
                })
                .to_string(),
            ),
        };
        let (applied, _) = import_portable_settings(&dir, &req).unwrap();
        assert_eq!(applied.profiles_added, 1);
        assert_eq!(applied.keys_imported, 1);
        let store = load_store(&dir);
        assert_eq!(store.profiles[0].api_key, "IMPORTED_KEY_XYZ");
        assert_eq!(store.active_profile, "p-new");
        assert_eq!(applied.update_source, "github");
        assert_eq!(applied.ui.lang, "zh-CN");
        let _ = stdfs::remove_dir_all(&dir);
    }

    #[test]
    fn import_rejects_bad_schema_and_duplicate_ids() {
        let dir = temp_dir("reject");
        let bad_schema = PortableImportRequest {
            settings: Some(json!({ "schema": "other.tool", "version": 1, "profiles": [] })),
            raw: None,
        };
        assert!(import_portable_settings(&dir, &bad_schema).is_err());
        let dup = PortableImportRequest {
            settings: Some(json!({
                "schema": PORTABLE_SCHEMA,
                "version": 1,
                "profiles": [
                    { "id": "a", "base_url": "https://a.example.invalid/v1", "model": "m" },
                    { "id": "a", "base_url": "https://b.example.invalid/v1", "model": "m" }
                ]
            })),
            raw: None,
        };
        assert!(import_portable_settings(&dir, &dup).is_err());
        // 没有任何 AI 字段时不得创建 config.toml
        let ui_only = PortableImportRequest {
            settings: Some(json!({ "schema": PORTABLE_SCHEMA, "version": 1, "ui": { "lang": "en" } })),
            raw: None,
        };
        let (applied, _) = import_portable_settings(&dir, &ui_only).unwrap();
        assert_eq!(applied.ui.lang, "en");
        assert!(!paths::config_toml_path(&dir).exists());
        let _ = stdfs::remove_dir_all(&dir);
    }
}
