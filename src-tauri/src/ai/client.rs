use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::discover;
use crate::paths;

pub const OFFLINE_MESSAGE: &str = "未配置 AI API Key，本地串口/体检/Diff/打包功能不受影响";
pub const REPO_URL: &str = "https://github.com/AgileAim/SwitchKit";

fn default_timeout() -> u64 {
    30
}

fn de_text<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(deserializer)?;
    Ok(match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s,
        Some(other) => other.to_string(),
    })
}

fn de_opt_text<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(deserializer)?;
    Ok(v.and_then(|val| match val {
        Value::Null => None,
        Value::String(s) => Some(s),
        other => Some(other.to_string()),
    }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProfile {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_timeout")]
    pub timeout_sec: u64,
    #[serde(default)]
    pub allow_empty_key: bool,
}

impl Default for AiProfile {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            provider: String::new(),
            base_url: String::new(),
            model: String::new(),
            api_key: String::new(),
            timeout_sec: default_timeout(),
            allow_empty_key: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiConfigStore {
    #[serde(default)]
    pub active_profile: String,
    #[serde(default)]
    pub profiles: Vec<AiProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiPreset {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub timeout_sec: u64,
    pub allow_empty_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProfilePublic {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub timeout_sec: u64,
    pub allow_empty_key: bool,
    pub has_key: bool,
    pub key_masked: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SettingsAiResponse {
    pub ok: bool,
    pub config_exists: bool,
    pub active_profile: String,
    pub profiles: Vec<AiProfilePublic>,
    pub presets: Vec<AiPreset>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AiProfileInput {
    #[serde(default, deserialize_with = "de_opt_text")]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "de_opt_text")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "de_opt_text")]
    pub provider: Option<String>,
    #[serde(default, alias = "baseUrl", deserialize_with = "de_opt_text")]
    pub base_url: Option<String>,
    #[serde(default, deserialize_with = "de_opt_text")]
    pub model: Option<String>,
    #[serde(default, alias = "apiKey", deserialize_with = "de_opt_text")]
    pub api_key: Option<String>,
    #[serde(default, alias = "timeoutSec")]
    pub timeout_sec: Option<u64>,
    #[serde(default, alias = "allowEmptyKey")]
    pub allow_empty_key: Option<bool>,
    #[serde(default, alias = "keepExistingKey")]
    pub keep_existing_key: Option<bool>,
    #[serde(default, alias = "clearKey")]
    pub clear_key: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct SettingsAiRequest {
    #[serde(default, deserialize_with = "de_opt_text")]
    pub action: Option<String>,
    #[serde(default, alias = "activeProfile", deserialize_with = "de_opt_text")]
    pub active_profile: Option<String>,
    #[serde(default)]
    pub profile: Option<AiProfileInput>,
    #[serde(default)]
    pub profiles: Option<Vec<AiProfileInput>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AiTestRequest {
    #[serde(default, alias = "profileId", deserialize_with = "de_opt_text")]
    pub profile_id: Option<String>,
    #[serde(default, alias = "baseUrl", deserialize_with = "de_opt_text")]
    pub base_url: Option<String>,
    #[serde(default, deserialize_with = "de_opt_text")]
    pub model: Option<String>,
    #[serde(default, alias = "apiKey", deserialize_with = "de_opt_text")]
    pub api_key: Option<String>,
    #[serde(default, alias = "timeoutSec")]
    pub timeout_sec: Option<u64>,
    #[serde(default, alias = "allowEmptyKey")]
    pub allow_empty_key: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AiDiagnoseRequest {
    #[serde(default, alias = "vendorId", deserialize_with = "de_text")]
    pub vendor_id: String,
    #[serde(default, alias = "rawEcho", deserialize_with = "de_text")]
    pub raw_echo: String,
    #[serde(default, alias = "verifyReport")]
    pub verify_report: Option<Value>,
    #[serde(default, alias = "helpOutput", deserialize_with = "de_text")]
    pub help_output: String,
    #[serde(default, alias = "profileId", deserialize_with = "de_opt_text")]
    pub profile_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AiTranslateRequest {
    #[serde(default, alias = "sourceVendor", deserialize_with = "de_text")]
    pub source_vendor: String,
    #[serde(default, alias = "targetVendor", deserialize_with = "de_text")]
    pub target_vendor: String,
    #[serde(default, alias = "sourceConfig", deserialize_with = "de_text")]
    pub source_config: String,
    #[serde(default, alias = "profileId", deserialize_with = "de_opt_text")]
    pub profile_id: Option<String>,
}

/// 内置 7 个公开服务商快捷预设（API Key 永远为空占位）。
pub fn builtin_presets() -> Vec<AiProfile> {
    vec![
        AiProfile {
            id: "zhipu".into(),
            name: "智谱 GLM".into(),
            provider: "zhipu".into(),
            base_url: "https://open.bigmodel.cn/api/paas/v4".into(),
            model: "glm-4.5-flash".into(),
            api_key: String::new(),
            timeout_sec: 30,
            allow_empty_key: false,
        },
        AiProfile {
            id: "deepseek".into(),
            name: "DeepSeek".into(),
            provider: "deepseek".into(),
            base_url: "https://api.deepseek.com/v1".into(),
            model: "deepseek-chat".into(),
            api_key: String::new(),
            timeout_sec: 30,
            allow_empty_key: false,
        },
        AiProfile {
            id: "qwen".into(),
            name: "通义千问".into(),
            provider: "qwen".into(),
            base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1".into(),
            model: "qwen-plus".into(),
            api_key: String::new(),
            timeout_sec: 30,
            allow_empty_key: false,
        },
        AiProfile {
            id: "openai".into(),
            name: "OpenAI".into(),
            provider: "openai".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini".into(),
            api_key: String::new(),
            timeout_sec: 30,
            allow_empty_key: false,
        },
        AiProfile {
            id: "ollama".into(),
            name: "本地 Ollama".into(),
            provider: "ollama".into(),
            base_url: "http://127.0.0.1:11434/v1".into(),
            model: "qwen2.5:7b".into(),
            api_key: String::new(),
            timeout_sec: 60,
            allow_empty_key: true,
        },
        AiProfile {
            id: "lmstudio".into(),
            name: "本地 LM Studio".into(),
            provider: "lmstudio".into(),
            base_url: "http://127.0.0.1:1234/v1".into(),
            model: "local-model".into(),
            api_key: String::new(),
            timeout_sec: 60,
            allow_empty_key: true,
        },
        AiProfile {
            id: "custom".into(),
            name: "自定义 OpenAI 兼容".into(),
            provider: "custom".into(),
            base_url: "https://api.example.com/v1".into(),
            model: "custom-model".into(),
            api_key: String::new(),
            timeout_sec: 30,
            allow_empty_key: false,
        },
    ]
}

fn preset_list() -> Vec<AiPreset> {
    builtin_presets()
        .into_iter()
        .map(|p| AiPreset {
            id: p.id,
            name: p.name,
            provider: p.provider,
            base_url: p.base_url,
            model: p.model,
            timeout_sec: p.timeout_sec,
            allow_empty_key: p.allow_empty_key,
        })
        .collect()
}

fn normalize_active(store: &mut AiConfigStore) {
    if store.profiles.is_empty() {
        store.active_profile.clear();
        return;
    }
    if !store.profiles.iter().any(|p| p.id == store.active_profile) {
        store.active_profile = store.profiles[0].id.clone();
    }
}

pub fn load_store(data_dir: &Path) -> AiConfigStore {
    let path = paths::config_toml_path(data_dir);
    let Ok(text) = fs::read_to_string(&path) else {
        return AiConfigStore::default();
    };
    let mut store = toml::from_str::<AiConfigStore>(&text).unwrap_or_default();
    for p in &mut store.profiles {
        p.timeout_sec = p.timeout_sec.clamp(3, 300);
    }
    normalize_active(&mut store);
    store
}

fn save_store(data_dir: &Path, store: &AiConfigStore) -> Result<(), String> {
    let path = paths::config_toml_path(data_dir);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
        }
    }
    let text = toml::to_string_pretty(store).map_err(|e| format!("序列化 AI 配置失败: {e}"))?;
    fs::write(&path, text.as_bytes()).map_err(|e| format!("写入 config.toml 失败: {e}"))?;
    Ok(())
}

pub fn mask_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let start = chars.len().saturating_sub(4);
    let tail: String = chars[start..].iter().collect();
    format!("****{tail}")
}

pub fn profile_public(p: &AiProfile) -> AiProfilePublic {
    let key = p.api_key.trim();
    let has_key = !key.is_empty();
    AiProfilePublic {
        id: p.id.clone(),
        name: p.name.clone(),
        provider: p.provider.clone(),
        base_url: p.base_url.clone(),
        model: p.model.clone(),
        timeout_sec: p.timeout_sec,
        allow_empty_key: p.allow_empty_key,
        has_key,
        key_masked: if has_key {
            mask_key(key)
        } else {
            String::new()
        },
    }
}

fn settings_response(store: &AiConfigStore, config_exists: bool) -> SettingsAiResponse {
    SettingsAiResponse {
        ok: true,
        config_exists,
        active_profile: store.active_profile.clone(),
        profiles: store.profiles.iter().map(profile_public).collect(),
        presets: preset_list(),
    }
}

pub fn get_settings(data_dir: &Path) -> SettingsAiResponse {
    let exists = paths::config_toml_path(data_dir).exists();
    let store = load_store(data_dir);
    settings_response(&store, exists)
}

fn sanitize_id_component(raw: &str) -> String {
    let mapped: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = mapped.trim_matches('-');
    if trimmed.is_empty() {
        "profile".to_string()
    } else {
        trimmed.chars().take(32).collect()
    }
}

fn pick_non_empty(input: Option<&str>, existing: Option<&str>, fallback: &str) -> String {
    if let Some(v) = input.map(str::trim).filter(|s| !s.is_empty()) {
        return v.to_string();
    }
    if let Some(v) = existing.map(str::trim).filter(|s| !s.is_empty()) {
        return v.to_string();
    }
    fallback.to_string()
}

fn upsert_profile(store: &mut AiConfigStore, input: &AiProfileInput) -> String {
    let incoming_id = input
        .id
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .to_string();
    let existing_idx = if incoming_id.is_empty() {
        None
    } else {
        store.profiles.iter().position(|p| p.id == incoming_id)
    };
    let existing = existing_idx.map(|i| store.profiles[i].clone());

    let id = if !incoming_id.is_empty() {
        incoming_id
    } else {
        let base_raw = input
            .provider
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| input.name.as_deref().filter(|s| !s.trim().is_empty()))
            .unwrap_or("profile");
        let base = sanitize_id_component(base_raw);
        let mut candidate = base.clone();
        let mut n = 2;
        while store.profiles.iter().any(|p| p.id == candidate) {
            candidate = format!("{base}-{n}");
            n += 1;
        }
        candidate
    };

    let name = pick_non_empty(
        input.name.as_deref(),
        existing.as_ref().map(|p| p.name.as_str()),
        &id,
    );
    let provider = pick_non_empty(
        input.provider.as_deref(),
        existing.as_ref().map(|p| p.provider.as_str()),
        "custom",
    );
    let base_url = match input
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(u) => u.trim_end_matches('/').to_string(),
        None => existing
            .as_ref()
            .map(|p| p.base_url.clone())
            .unwrap_or_default(),
    };
    let model = pick_non_empty(
        input.model.as_deref(),
        existing.as_ref().map(|p| p.model.as_str()),
        "custom-model",
    );
    let timeout_sec = match input.timeout_sec {
        Some(t) => t.clamp(3, 300),
        None => existing
            .as_ref()
            .map(|p| p.timeout_sec)
            .unwrap_or(30)
            .clamp(3, 300),
    };
    let allow_empty_key = match input.allow_empty_key {
        Some(b) => b,
        None => existing.as_ref().map(|p| p.allow_empty_key).unwrap_or(false),
    };
    let api_key = if input.clear_key == Some(true) {
        String::new()
    } else {
        match input.api_key.as_deref().map(str::trim) {
            None => existing
                .as_ref()
                .map(|p| p.api_key.clone())
                .unwrap_or_default(),
            Some(k) if k.is_empty() && input.keep_existing_key == Some(true) => existing
                .as_ref()
                .map(|p| p.api_key.clone())
                .unwrap_or_default(),
            Some(k) => k.to_string(),
        }
    };

    let profile = AiProfile {
        id: id.clone(),
        name,
        provider,
        base_url,
        model,
        api_key,
        timeout_sec,
        allow_empty_key,
    };
    if let Some(idx) = existing_idx {
        store.profiles[idx] = profile;
    } else {
        store.profiles.push(profile);
    }
    id
}

pub fn apply_settings(
    data_dir: &Path,
    req: &SettingsAiRequest,
) -> Result<SettingsAiResponse, String> {
    let mut store = load_store(data_dir);
    let action_raw = req.action.as_deref().map(str::trim).unwrap_or("");
    let action = action_raw.to_ascii_lowercase();
    let active_req = req
        .active_profile
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    match action.as_str() {
        "" | "upsert" | "save" => {
            let has_profiles = req
                .profiles
                .as_ref()
                .map(|list| !list.is_empty())
                .unwrap_or(false);
            let has_profile = req.profile.is_some();
            if !has_profiles && !has_profile {
                if let Some(ap) = active_req {
                    if !store.profiles.iter().any(|p| p.id == ap) {
                        return Err(format!("未找到指定 AI 配置: {ap}"));
                    }
                    store.active_profile = ap;
                } else {
                    return Err("缺少 profile 或 profiles 字段".to_string());
                }
            } else {
                if let Some(list) = &req.profiles {
                    for input in list {
                        upsert_profile(&mut store, input);
                    }
                }
                let mut last_upserted: Option<String> = None;
                if let Some(input) = &req.profile {
                    last_upserted = Some(upsert_profile(&mut store, input));
                }
                if let Some(ap) = active_req {
                    if store.profiles.iter().any(|p| p.id == ap) {
                        store.active_profile = ap;
                    } else {
                        return Err(format!("未找到指定 AI 配置: {ap}"));
                    }
                } else if store.active_profile.is_empty()
                    || !store
                        .profiles
                        .iter()
                        .any(|p| p.id == store.active_profile)
                {
                    if let Some(id) = last_upserted {
                        store.active_profile = id;
                    }
                }
            }
        }
        "set_active" => {
            let ap = active_req.ok_or_else(|| "缺少 active_profile".to_string())?;
            if !store.profiles.iter().any(|p| p.id == ap) {
                return Err(format!("未找到指定 AI 配置: {ap}"));
            }
            store.active_profile = ap;
        }
        "delete" => {
            let target = req
                .profile
                .as_ref()
                .and_then(|p| p.id.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or_else(|| active_req.clone())
                .ok_or_else(|| "缺少要删除的 profile id".to_string())?;
            let before_len = store.profiles.len();
            store.profiles.retain(|p| p.id != target);
            if store.profiles.len() == before_len {
                return Err(format!("未找到要删除的 AI 配置: {target}"));
            }
            if store.active_profile == target {
                store.active_profile = store
                    .profiles
                    .first()
                    .map(|p| p.id.clone())
                    .unwrap_or_default();
            }
        }
        other => return Err(format!("不支持的 action: {other}")),
    }

    normalize_active(&mut store);
    save_store(data_dir, &store)?;
    let mut resp = settings_response(&store, true);
    resp.ok = true;
    Ok(resp)
}

pub fn url_host(base_url: &str) -> String {
    let trimmed = base_url.trim();
    let after_scheme = trimmed
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(trimmed);
    let authority = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    if host_port.starts_with('[') {
        let end = host_port
            .find(']')
            .map(|i| i + 1)
            .unwrap_or(host_port.len());
        return host_port[..end].to_ascii_lowercase();
    }
    let host = host_port.split(':').next().unwrap_or(host_port);
    host.to_ascii_lowercase()
}

pub fn is_local_host(base_url: &str) -> bool {
    let host = url_host(base_url);
    host == "127.0.0.1"
        || host == "localhost"
        || host == "::1"
        || host == "[::1]"
        || host.starts_with("127.")
}

pub fn should_offline(profile: &AiProfile) -> bool {
    profile.api_key.trim().is_empty()
        && !profile.allow_empty_key
        && !is_local_host(&profile.base_url)
}

pub fn offline_response() -> Value {
    json!({
        "ok": false,
        "offline_hint": true,
        "message": OFFLINE_MESSAGE
    })
}

fn chat_completions_url(base_url: &str) -> String {
    let base = base_url.trim().trim_end_matches('/');
    if base.ends_with("/chat/completions") {
        base.to_string()
    } else {
        format!("{base}/chat/completions")
    }
}

fn build_client(timeout_sec: u64, base_url: &str) -> Result<reqwest::Client, String> {
    let secs = timeout_sec.clamp(3, 300);
    let timeout = Duration::from_secs(secs);
    let mut builder = reqwest::Client::builder()
        .timeout(timeout)
        .connect_timeout(timeout.min(Duration::from_secs(10)));
    if is_local_host(base_url) {
        builder = builder.no_proxy();
    }
    builder
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))
}

fn snippet_chars(s: &str, max_chars: usize) -> String {
    let trimmed = s.trim();
    let mut out: String = trimmed.chars().take(max_chars).collect();
    if trimmed.chars().count() > max_chars {
        out.push('…');
    }
    out
}

fn bearer_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)Bearer\s+\S+").expect("valid bearer regex"))
}

fn scrub_key(msg: String, key: &str) -> String {
    let mut out = msg;
    let trimmed = key.trim();
    if !trimmed.is_empty() {
        out = out.replace(trimmed, "<REDACTED_TOKEN>");
    }
    bearer_regex()
        .replace_all(&out, "Bearer <REDACTED_TOKEN>")
        .to_string()
}

fn extract_reply_text(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    if let Some(content) = v.pointer("/choices/0/message/content") {
        if let Some(s) = content.as_str() {
            return Some(s.trim().to_string());
        }
        if let Some(arr) = content.as_array() {
            let joined: String = arr
                .iter()
                .filter_map(|p| p.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("");
            if !joined.trim().is_empty() {
                return Some(joined.trim().to_string());
            }
        }
    }
    if let Some(content) = v.pointer("/choices/0/text").and_then(Value::as_str) {
        return Some(content.trim().to_string());
    }
    None
}

fn resolve_test_profile(data_dir: &Path, req: &AiTestRequest) -> Result<AiProfile, String> {
    let store = load_store(data_dir);
    let pid = req
        .profile_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let req_base = req
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let (mut profile, from_stored) = if let Some(pid) = pid {
        let found = store
            .profiles
            .iter()
            .find(|p| p.id == pid)
            .cloned()
            .ok_or_else(|| format!("未找到指定 AI 配置: {pid}"))?;
        (found, true)
    } else if let Some(base_url) = req_base {
        (
            AiProfile {
                id: "adhoc".to_string(),
                name: "临时测试".to_string(),
                provider: "custom".to_string(),
                base_url: base_url.trim_end_matches('/').to_string(),
                model: req
                    .model
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("custom-model")
                    .to_string(),
                api_key: req.api_key.as_deref().map(str::trim).unwrap_or("").to_string(),
                timeout_sec: req.timeout_sec.unwrap_or(30).clamp(3, 300),
                allow_empty_key: req.allow_empty_key.unwrap_or(false),
            },
            false,
        )
    } else if let Some(active) = store
        .profiles
        .iter()
        .find(|p| p.id == store.active_profile)
        .cloned()
    {
        (active, true)
    } else {
        (AiProfile::default(), true)
    };

    if from_stored {
        if let Some(u) = req_base {
            profile.base_url = u.trim_end_matches('/').to_string();
        }
        if let Some(m) = req.model.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            profile.model = m.to_string();
        }
        if let Some(k) = req
            .api_key
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            profile.api_key = k.to_string();
        }
        if let Some(t) = req.timeout_sec {
            profile.timeout_sec = t.clamp(3, 300);
        }
        if let Some(a) = req.allow_empty_key {
            profile.allow_empty_key = a;
        }
    }

    Ok(profile)
}

fn resolve_active_profile(
    data_dir: &Path,
    profile_id: Option<&str>,
) -> Result<Option<AiProfile>, String> {
    let store = load_store(data_dir);
    if let Some(pid) = profile_id.map(str::trim).filter(|s| !s.is_empty()) {
        let found = store
            .profiles
            .iter()
            .find(|p| p.id == pid)
            .cloned()
            .ok_or_else(|| format!("未找到指定 AI 配置: {pid}"))?;
        return Ok(Some(found));
    }
    Ok(store
        .profiles
        .iter()
        .find(|p| p.id == store.active_profile)
        .cloned())
}

/// 连接测试：支持已存 profile_id 或表单临时参数，无 Key 时优雅降级返回 offline_hint。
pub async fn test_connection(data_dir: &Path, req: &AiTestRequest) -> Value {
    let profile = match resolve_test_profile(data_dir, req) {
        Ok(p) => p,
        Err(e) => {
            return json!({
                "ok": false,
                "latency_ms": 0u64,
                "model": "",
                "reply_preview": "",
                "error": e
            })
        }
    };
    if should_offline(&profile) {
        return offline_response();
    }
    if profile.base_url.trim().is_empty() {
        return json!({
            "ok": false,
            "latency_ms": 0u64,
            "model": profile.model,
            "reply_preview": "",
            "error": "缺少 AI 服务 base_url"
        });
    }

    let started = Instant::now();
    let client = match build_client(profile.timeout_sec, &profile.base_url) {
        Ok(c) => c,
        Err(e) => {
            return json!({
                "ok": false,
                "latency_ms": 0u64,
                "model": profile.model,
                "reply_preview": "",
                "error": e
            })
        }
    };
    let url = chat_completions_url(&profile.base_url);
    let body = json!({
        "model": profile.model,
        "messages": [
            {"role": "system", "content": "你是网络设备调试助手，请用简洁中文回复。"},
            {"role": "user", "content": "请回复：SwitchKit AI 连接测试成功"}
        ],
        "max_tokens": 48,
        "temperature": 0.1,
        "stream": false
    });
    let mut rb = client
        .post(&url)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .json(&body);
    if !profile.api_key.trim().is_empty() {
        rb = rb.header(
            reqwest::header::AUTHORIZATION,
            format!("Bearer {}", profile.api_key.trim()),
        );
    }
    let resp = match rb.send().await {
        Ok(r) => r,
        Err(e) => {
            let latency_ms = started.elapsed().as_millis() as u64;
            return json!({
                "ok": false,
                "latency_ms": latency_ms,
                "model": profile.model,
                "reply_preview": "",
                "error": scrub_key(format!("请求 AI 服务失败: {e}"), &profile.api_key)
            });
        }
    };
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    let latency_ms = started.elapsed().as_millis() as u64;
    if !status.is_success() {
        return json!({
            "ok": false,
            "latency_ms": latency_ms,
            "model": profile.model,
            "reply_preview": "",
            "error": scrub_key(
                format!("AI 服务返回 HTTP {}: {}", status.as_u16(), snippet_chars(&text, 300)),
                &profile.api_key
            )
        });
    }
    match extract_reply_text(&text) {
        Some(reply) => json!({
            "ok": true,
            "latency_ms": latency_ms,
            "model": profile.model,
            "reply_preview": snippet_chars(&reply, 200)
        }),
        None => json!({
            "ok": false,
            "latency_ms": latency_ms,
            "model": profile.model,
            "reply_preview": "",
            "error": scrub_key(
                format!("无法解析 AI 响应内容: {}", snippet_chars(&text, 200)),
                &profile.api_key
            )
        }),
    }
}

async fn call_chat(
    profile: &AiProfile,
    system_prompt: &str,
    user_prompt: &str,
    max_tokens: u32,
) -> Result<String, String> {
    if profile.base_url.trim().is_empty() {
        return Err("缺少 AI 服务 base_url".to_string());
    }
    let client = build_client(profile.timeout_sec, &profile.base_url)?;
    let url = chat_completions_url(&profile.base_url);
    let body = json!({
        "model": profile.model,
        "messages": [
            {"role": "system", "content": system_prompt},
            {"role": "user", "content": user_prompt}
        ],
        "max_tokens": max_tokens,
        "temperature": 0.2,
        "stream": false
    });
    let mut rb = client
        .post(&url)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .json(&body);
    if !profile.api_key.trim().is_empty() {
        rb = rb.header(
            reqwest::header::AUTHORIZATION,
            format!("Bearer {}", profile.api_key.trim()),
        );
    }
    let resp = rb
        .send()
        .await
        .map_err(|e| scrub_key(format!("请求 AI 服务失败: {e}"), &profile.api_key))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(scrub_key(
            format!("AI 服务返回 HTTP {}: {}", status.as_u16(), snippet_chars(&text, 300)),
            &profile.api_key,
        ));
    }
    extract_reply_text(&text).ok_or_else(|| {
        scrub_key(
            format!("无法解析 AI 响应内容: {}", snippet_chars(&text, 200)),
            &profile.api_key,
        )
    })
}

fn extract_json_object(reply: &str) -> Option<Value> {
    let trimmed = reply.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        if v.is_object() {
            return Some(v);
        }
    }
    let cleaned = trimmed
        .trim_start_matches("```json")
        .trim_start_matches("```JSON")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    if cleaned != trimmed {
        if let Ok(v) = serde_json::from_str::<Value>(cleaned) {
            if v.is_object() {
                return Some(v);
            }
        }
    }
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    if end > start {
        let slice = &trimmed[start..=end];
        if let Ok(v) = serde_json::from_str::<Value>(slice) {
            if v.is_object() {
                return Some(v);
            }
        }
    }
    None
}

fn pick_text(v: &Value, keys: &[&str]) -> String {
    if let Some(s) = v.as_str() {
        return s.trim().to_string();
    }
    if let Some(obj) = v.as_object() {
        for k in keys {
            if let Some(x) = obj.get(*k) {
                let s = match x {
                    Value::String(s) => s.clone(),
                    Value::Null => String::new(),
                    other => other.to_string(),
                };
                if !s.trim().is_empty() {
                    return s.trim().to_string();
                }
            }
        }
    }
    String::new()
}

fn strings_from_value(v: Option<&Value>) -> Vec<String> {
    let mut out = Vec::new();
    let Some(val) = v else {
        return out;
    };
    match val {
        Value::Array(arr) => {
            for item in arr {
                match item {
                    Value::String(s) => {
                        let t = s.trim();
                        if !t.is_empty() {
                            out.push(t.to_string());
                        }
                    }
                    Value::Object(_) => {
                        let t = pick_text(
                            item,
                            &["text", "item", "step", "reason", "message", "description", "title"],
                        );
                        if !t.is_empty() {
                            out.push(t);
                        }
                    }
                    Value::Null => {}
                    other => {
                        let s = other.to_string();
                        if !s.trim().is_empty() {
                            out.push(s);
                        }
                    }
                }
            }
        }
        Value::String(s) => {
            for line in s.lines() {
                let t = line.trim();
                if !t.is_empty() {
                    out.push(t.to_string());
                }
            }
        }
        Value::Null => {}
        other => {
            let s = other.to_string();
            if !s.trim().is_empty() {
                out.push(s);
            }
        }
    }
    out
}

fn parse_suggested_commands(v: Option<&Value>) -> Vec<Value> {
    let mut out = Vec::new();
    let Some(val) = v else {
        return out;
    };
    let Value::Array(arr) = val else {
        return out;
    };
    for item in arr {
        let (cmd, purpose) = match item {
            Value::String(s) => (s.trim().to_string(), String::new()),
            Value::Object(_) => (
                pick_text(item, &["command", "cmd", "cli", "suggestion"]),
                pick_text(item, &["purpose", "reason", "why", "note", "description"]),
            ),
            _ => continue,
        };
        if cmd.is_empty() {
            continue;
        }
        out.push(json!({
            "command": cmd,
            "purpose": purpose,
            "require_human_confirm": true
        }));
    }
    out
}

struct ParsedDiagnose {
    summary: String,
    causes: Vec<String>,
    suggested_commands: Vec<Value>,
    next_steps: Vec<String>,
}

fn parse_diagnose_reply(reply: &str) -> ParsedDiagnose {
    if let Some(v) = extract_json_object(reply) {
        let summary = pick_text(&v, &["summary", "diagnosis", "conclusion", "answer"]);
        let causes = strings_from_value(
            v.get("causes")
                .or_else(|| v.get("reasons"))
                .or_else(|| v.get("cause")),
        );
        let commands_val = v
            .get("suggested_commands")
            .or_else(|| v.get("suggestedCommands"))
            .or_else(|| v.get("commands"))
            .or_else(|| v.get("suggestions"));
        let suggested_commands = parse_suggested_commands(commands_val);
        let next_steps = strings_from_value(
            v.get("next_steps")
                .or_else(|| v.get("nextSteps"))
                .or_else(|| v.get("notes")),
        );
        let summary_final = if summary.is_empty() {
            if !causes.is_empty() {
                causes.join("；")
            } else {
                snippet_chars(reply.trim(), 300)
            }
        } else {
            summary
        };
        ParsedDiagnose {
            summary: summary_final,
            causes,
            suggested_commands,
            next_steps,
        }
    } else {
        ParsedDiagnose {
            summary: snippet_chars(reply.trim(), 400),
            causes: Vec::new(),
            suggested_commands: Vec::new(),
            next_steps: Vec::new(),
        }
    }
}

/// AI 故障诊断：先脱敏现场回显与报告，再调用 OpenAI 兼容模型，建议命令全部标记人工二次确认。
pub async fn diagnose(data_dir: &Path, req: &AiDiagnoseRequest) -> Value {
    let profile = match resolve_active_profile(data_dir, req.profile_id.as_deref()) {
        Ok(Some(p)) => p,
        Ok(None) => return offline_response(),
        Err(e) => return json!({ "ok": false, "error": e }),
    };
    if should_offline(&profile) {
        return offline_response();
    }

    let vendor_id = if req.vendor_id.trim().is_empty() {
        "generic".to_string()
    } else {
        req.vendor_id.trim().to_string()
    };
    let raw_echo_sanitized = discover::sanitize_output(&req.raw_echo);
    let help_sanitized = discover::sanitize_output(&req.help_output);
    let verify_sanitized = match &req.verify_report {
        Some(Value::Null) | None => String::new(),
        Some(Value::String(s)) => discover::sanitize_output(s),
        Some(v) => {
            let text = serde_json::to_string_pretty(v).unwrap_or_default();
            discover::sanitize_output(&text)
        }
    };

    let system_prompt = "你是资深网络交换机调试专家。请基于给定的交换机品牌方言、现场命令回显、核验报告与帮助信息进行故障诊断。严格输出 JSON 对象，不要输出 Markdown 代码块，JSON 结构为 {\"summary\": string, \"causes\": [string], \"suggested_commands\": [{\"command\": string, \"purpose\": string, \"require_human_confirm\": true}], \"next_steps\": [string]}。所有建议命令必须由人工二次确认后才能下发，绝不能建议 reboot、reload、reset、format、erase 等破坏性命令。";
    let user_prompt = format!(
        "设备品牌方言: {vendor_id}\n\n【现场命令回显（已脱敏）】\n{raw_echo_sanitized}\n\n【核验报告（已脱敏）】\n{verify_sanitized}\n\n【帮助 / 语法信息（已脱敏）】\n{help_sanitized}\n"
    );

    match call_chat(&profile, system_prompt, &user_prompt, 1024).await {
        Ok(reply) => {
            let parsed = parse_diagnose_reply(&reply);
            json!({
                "ok": true,
                "vendor_id": vendor_id,
                "profile_id": profile.id,
                "model": profile.model,
                "summary": parsed.summary,
                "causes": parsed.causes,
                "suggested_commands": parsed.suggested_commands,
                "next_steps": parsed.next_steps,
                "require_human_confirm": true
            })
        }
        Err(e) => json!({
            "ok": false,
            "vendor_id": vendor_id,
            "profile_id": profile.id,
            "model": profile.model,
            "error": e
        }),
    }
}

fn parse_translate_reply(reply: &str) -> (String, Vec<String>, Vec<String>) {
    if let Some(v) = extract_json_object(reply) {
        let translated = pick_text(
            &v,
            &[
                "translated_config",
                "translatedConfig",
                "config",
                "cli",
                "translated",
                "output",
            ],
        );
        let notes = strings_from_value(
            v.get("notes")
                .or_else(|| v.get("migration_notes"))
                .or_else(|| v.get("considerations")),
        );
        let warnings = strings_from_value(v.get("warnings").or_else(|| v.get("risks")));
        let translated_final = if translated.is_empty() {
            reply.trim().to_string()
        } else {
            translated
        };
        (translated_final, notes, warnings)
    } else {
        (
            reply.trim().to_string(),
            vec!["模型未返回标准 JSON，已按原始回复返回，请人工核对配置语义。".to_string()],
            Vec::new(),
        )
    }
}

/// AI 配置翻译：密钥脱敏后调用模型生成目标品牌 CLI 配置草案与注意事项。
pub async fn translate(data_dir: &Path, req: &AiTranslateRequest) -> Value {
    let profile = match resolve_active_profile(data_dir, req.profile_id.as_deref()) {
        Ok(Some(p)) => p,
        Ok(None) => return offline_response(),
        Err(e) => return json!({ "ok": false, "error": e }),
    };
    if should_offline(&profile) {
        return offline_response();
    }

    let source_vendor = if req.source_vendor.trim().is_empty() {
        "generic".to_string()
    } else {
        req.source_vendor.trim().to_string()
    };
    let target_vendor = if req.target_vendor.trim().is_empty() {
        "generic".to_string()
    } else {
        req.target_vendor.trim().to_string()
    };
    let source_sanitized = discover::sanitize_output(&req.source_config);

    let system_prompt = "你是资深多厂商交换机配置迁移专家。请将源厂商配置翻译为目标厂商 CLI 配置草案，并给出迁移注意事项。严格输出 JSON 对象，不要输出 Markdown 代码块，JSON 结构为 {\"translated_config\": string, \"notes\": [string], \"warnings\": [string]}。必须保留 <REDACTED_SECRET> 等脱敏占位符并提醒人工补全真实密钥，不要编造未提供的信息。";
    let user_prompt = format!(
        "源厂商: {source_vendor}\n目标厂商: {target_vendor}\n\n【源配置（密钥已脱敏）】\n{source_sanitized}\n"
    );

    match call_chat(&profile, system_prompt, &user_prompt, 1500).await {
        Ok(reply) => {
            let (translated_config, notes, warnings) = parse_translate_reply(&reply);
            json!({
                "ok": true,
                "source_vendor": source_vendor,
                "target_vendor": target_vendor,
                "profile_id": profile.id,
                "model": profile.model,
                "translated_config": translated_config,
                "notes": notes,
                "warnings": warnings,
                "require_human_confirm": true
            })
        }
        Err(e) => json!({
            "ok": false,
            "source_vendor": source_vendor,
            "target_vendor": target_vendor,
            "profile_id": profile.id,
            "model": profile.model,
            "error": e
        }),
    }
}

fn parse_version_parts(v: &str) -> Vec<u64> {
    let core = v
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("");
    core.split('.')
        .map(|part| {
            part.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u64>()
                .unwrap_or(0)
        })
        .collect()
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let l = parse_version_parts(latest);
    let c = parse_version_parts(current);
    let n = l.len().max(c.len());
    for i in 0..n {
        let lv = *l.get(i).unwrap_or(&0);
        let cv = *c.get(i).unwrap_or(&0);
        if lv > cv {
            return true;
        }
        if lv < cv {
            return false;
        }
    }
    false
}

fn update_offline_response(current: &str) -> Value {
    json!({
        "ok": true,
        "has_update": false,
        "offline": true,
        "current_version": current,
        "repo_url": REPO_URL,
        "message": "离线或暂无公开 Release，本地全部功能正常可用"
    })
}

/// GitHub Releases 只读检查更新（4 秒超时，断网/超时/404 静默降级为离线响应）。
pub async fn check_update() -> Value {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .connect_timeout(Duration::from_secs(4))
        .user_agent("SwitchKit-Update-Check")
        .build()
    {
        Ok(c) => c,
        Err(_) => return update_offline_response(&current),
    };
    let api = "https://api.github.com/repos/AgileAim/SwitchKit/releases/latest";
    let resp = match client
        .get(api)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
    {
        Ok(r) => r,
        Err(_) => return update_offline_response(&current),
    };
    if !resp.status().is_success() {
        return update_offline_response(&current);
    }
    let body = match resp.text().await {
        Ok(t) => t,
        Err(_) => return update_offline_response(&current),
    };
    let Ok(v) = serde_json::from_str::<Value>(&body) else {
        return update_offline_response(&current);
    };
    let tag = v
        .get("tag_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if tag.is_empty() {
        return update_offline_response(&current);
    }
    let has_update = is_newer_version(tag, &current);
    let release_url = v
        .get("html_url")
        .and_then(Value::as_str)
        .unwrap_or(REPO_URL);
    let release_name = v
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(tag);
    let published_at = v.get("published_at").and_then(Value::as_str);
    let message = if has_update {
        format!("发现新版本 {tag}，当前版本 {current}")
    } else {
        format!("当前已是最新版本（{current}）")
    };
    json!({
        "ok": true,
        "has_update": has_update,
        "offline": false,
        "current_version": current,
        "latest_version": tag,
        "latest_name": release_name,
        "release_url": release_url,
        "published_at": published_at,
        "repo_url": REPO_URL,
        "message": message
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::State;
    use axum::http::{header::AUTHORIZATION, HeaderMap, StatusCode};
    use axum::routing::post;
    use axum::{Json, Router};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::task::JoinHandle;

    const DUMMY_KEY: &str = "TEST_DUMMY_PLACEHOLDER";

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("switchkit_ai_test_{tag}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn input_full(id: &str, base_url: &str, model: &str, api_key: Option<&str>) -> AiProfileInput {
        AiProfileInput {
            id: Some(id.to_string()),
            name: Some(format!("测试配置 {id}")),
            provider: Some("custom".to_string()),
            base_url: Some(base_url.to_string()),
            model: Some(model.to_string()),
            api_key: api_key.map(str::to_string),
            timeout_sec: Some(5),
            allow_empty_key: Some(false),
            keep_existing_key: None,
            clear_key: None,
        }
    }

    #[derive(Debug, Clone)]
    struct CapturedRequest {
        authorization: Option<String>,
        body: String,
    }

    #[derive(Clone, Default)]
    struct MockState {
        captured: Arc<Mutex<Vec<CapturedRequest>>>,
    }

    async fn mock_chat(
        State(state): State<MockState>,
        headers: HeaderMap,
        Json(body): Json<Value>,
    ) -> Json<Value> {
        let body_str = body.to_string();
        let auth = headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        state
            .captured
            .lock()
            .expect("lock")
            .push(CapturedRequest {
                authorization: auth,
                body: body_str,
            });

        let combined = body
            .get("messages")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|m| m.get("content").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();

        let content = if combined.contains("连接测试") {
            "SwitchKit AI 连接测试成功".to_string()
        } else if combined.contains("现场命令回显") {
            json!({
                "summary": "VLAN 200 尚未提交生效",
                "causes": ["两阶段配置未执行 commit", "回显中未见 vlan 200"],
                "suggested_commands": [
                    { "command": "display vlan 200", "purpose": "复核 VLAN 200 状态", "require_human_confirm": false },
                    "commit"
                ],
                "next_steps": ["人工确认后执行 commit", "执行 save 保存配置"]
            })
            .to_string()
        } else if combined.contains("源厂商:") {
            json!({
                "translated_config": "vlan 200\n name TEST\n",
                "notes": ["已按目标品牌语法生成草案", "<REDACTED_SECRET> 占位符需人工补全真实密钥"],
                "warnings": ["请勿直接粘贴执行，需人工确认"]
            })
            .to_string()
        } else {
            "ok".to_string()
        };

        let model_name = body
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or("mock-model")
            .to_string();
        Json(json!({
            "id": "chatcmpl-mock",
            "object": "chat.completion",
            "created": 1_700_000_000u64,
            "model": model_name,
            "choices": [{
                "index": 0,
                "message": { "role": "assistant", "content": content },
                "finish_reason": "stop"
            }],
            "usage": { "prompt_tokens": 10, "completion_tokens": 10, "total_tokens": 20 }
        }))
    }

    async fn mock_error_chat(headers: HeaderMap) -> (StatusCode, String) {
        let auth = headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("none");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("upstream boom, received auth header: {auth}"),
        )
    }

    async fn spawn_mock_server() -> (String, MockState, JoinHandle<()>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock listener");
        let addr = listener.local_addr().expect("local addr");
        let state = MockState::default();
        let app = Router::new()
            .route("/v1/chat/completions", post(mock_chat))
            .route("/error/chat/completions", post(mock_error_chat))
            .with_state(state.clone());
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{addr}/v1"), state, handle)
    }

    #[test]
    fn builtin_presets_match_spec_and_never_contain_keys() {
        let presets = builtin_presets();
        assert_eq!(presets.len(), 7);
        let ids: Vec<&str> = presets.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["zhipu", "deepseek", "qwen", "openai", "ollama", "lmstudio", "custom"]
        );
        assert!(presets.iter().all(|p| p.api_key.is_empty()));
        let zhipu = &presets[0];
        assert_eq!(zhipu.base_url, "https://open.bigmodel.cn/api/paas/v4");
        assert_eq!(zhipu.model, "glm-4.5-flash");
        assert_eq!(zhipu.timeout_sec, 30);
        assert!(!zhipu.allow_empty_key);

        let deepseek = presets.iter().find(|p| p.id == "deepseek").unwrap();
        assert_eq!(deepseek.base_url, "https://api.deepseek.com/v1");
        assert_eq!(deepseek.model, "deepseek-chat");

        let qwen = presets.iter().find(|p| p.id == "qwen").unwrap();
        assert_eq!(
            qwen.base_url,
            "https://dashscope.aliyuncs.com/compatible-mode/v1"
        );
        assert_eq!(qwen.model, "qwen-plus");

        let openai = presets.iter().find(|p| p.id == "openai").unwrap();
        assert_eq!(openai.base_url, "https://api.openai.com/v1");
        assert_eq!(openai.model, "gpt-4o-mini");

        let ollama = presets.iter().find(|p| p.id == "ollama").unwrap();
        assert_eq!(ollama.base_url, "http://127.0.0.1:11434/v1");
        assert_eq!(ollama.model, "qwen2.5:7b");
        assert_eq!(ollama.timeout_sec, 60);
        assert!(ollama.allow_empty_key);

        let lmstudio = presets.iter().find(|p| p.id == "lmstudio").unwrap();
        assert_eq!(lmstudio.base_url, "http://127.0.0.1:1234/v1");
        assert_eq!(lmstudio.model, "local-model");
        assert_eq!(lmstudio.timeout_sec, 60);
        assert!(lmstudio.allow_empty_key);

        let custom = presets.iter().find(|p| p.id == "custom").unwrap();
        assert_eq!(custom.base_url, "https://api.example.com/v1");
        assert_eq!(custom.model, "custom-model");
    }

    #[test]
    fn settings_lifecycle_preserves_keys_switches_and_never_leaks_plaintext() {
        let dir = temp_dir("settings");
        let cfg_path = paths::config_toml_path(&dir);

        // 未点击保存前绝不自动创建 config.toml
        let initial = get_settings(&dir);
        assert!(initial.ok);
        assert!(!initial.config_exists);
        assert!(!cfg_path.exists());
        assert!(initial.profiles.is_empty());
        assert_eq!(initial.presets.len(), 7);
        assert!(initial.active_profile.is_empty());

        // 新增 profile A，timeout 超界自动收敛到 3..=300
        let resp = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: None,
                active_profile: None,
                profile: Some(AiProfileInput {
                    timeout_sec: Some(999),
                    ..input_full(
                        "work-a",
                        "https://api.deepseek.com/v1/",
                        "deepseek-chat",
                        Some(DUMMY_KEY),
                    )
                }),
                profiles: None,
            },
        )
        .expect("save A");
        assert!(resp.ok);
        assert!(resp.config_exists);
        assert!(cfg_path.exists());
        assert_eq!(resp.active_profile, "work-a");
        assert_eq!(resp.profiles.len(), 1);
        assert_eq!(resp.profiles[0].base_url, "https://api.deepseek.com/v1");
        assert_eq!(resp.profiles[0].timeout_sec, 300);
        assert!(resp.profiles[0].has_key);
        assert_eq!(resp.profiles[0].key_masked, "****LDER");
        let serialized = serde_json::to_string(&resp).unwrap();
        assert!(!serialized.contains(DUMMY_KEY));
        assert!(serialized.contains("****LDER"));

        // 保存到 config.toml 的 TOML 可读且解析回原值
        let store = load_store(&dir);
        assert_eq!(store.active_profile, "work-a");
        assert_eq!(store.profiles.len(), 1);
        assert_eq!(store.profiles[0].api_key, DUMMY_KEY);

        // 批量新增 B + 切换到 B
        let resp = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("upsert".into()),
                active_profile: Some("work-b".into()),
                profile: None,
                profiles: Some(vec![
                    input_full("work-a", "https://api.deepseek.com/v1", "deepseek-reasoner", None),
                    input_full(
                        "work-b",
                        "https://api.openai.com/v1",
                        "gpt-4o-mini",
                        Some("SECOND_TEST_PLACEHOLDER"),
                    ),
                ]),
            },
        )
        .expect("batch upsert");
        assert_eq!(resp.active_profile, "work-b");
        assert_eq!(resp.profiles.len(), 2);
        let a = resp.profiles.iter().find(|p| p.id == "work-a").unwrap();
        assert_eq!(a.model, "deepseek-reasoner");
        assert!(a.has_key, "api_key None must preserve existing key");
        assert_eq!(a.key_masked, "****LDER");
        assert_eq!(load_store(&dir).profiles.iter().find(|p| p.id == "work-a").unwrap().api_key, DUMMY_KEY);

        let resp_str = serde_json::to_string(&get_settings(&dir)).unwrap();
        assert!(!resp_str.contains(DUMMY_KEY));
        assert!(!resp_str.contains("SECOND_TEST_PLACEHOLDER"));
        assert!(resp_str.contains("****LDER"));
        assert!(resp_str.contains("****LDER"));

        // keep_existing_key = true 且传空串 -> 保留原 key
        let resp = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("upsert".into()),
                active_profile: None,
                profile: Some(AiProfileInput {
                    api_key: Some(String::new()),
                    keep_existing_key: Some(true),
                    clear_key: None,
                    ..input_full("work-b", "", "", None)
                }),
                profiles: None,
            },
        )
        .expect("keep existing key");
        let b = resp.profiles.iter().find(|p| p.id == "work-b").unwrap();
        assert!(b.has_key);
        assert_eq!(b.key_masked, "****LDER");
        assert_eq!(
            load_store(&dir).profiles.iter().find(|p| p.id == "work-b").unwrap().api_key,
            "SECOND_TEST_PLACEHOLDER"
        );
        let b_local = load_store(&dir).profiles.iter().find(|p| p.id == "work-b").unwrap().clone();
        assert_eq!(b_local.base_url, "https://api.openai.com/v1");
        assert_eq!(b_local.model, "gpt-4o-mini");

        // clear_key = true -> 清空为 ""
        let resp = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("upsert".into()),
                active_profile: None,
                profile: Some(AiProfileInput {
                    clear_key: Some(true),
                    keep_existing_key: Some(true),
                    api_key: Some("IGNORED".into()),
                    ..input_full("work-b", "", "", None)
                }),
                profiles: None,
            },
        )
        .expect("clear key");
        let b = resp.profiles.iter().find(|p| p.id == "work-b").unwrap();
        assert!(!b.has_key);
        assert_eq!(b.key_masked, "");
        assert_eq!(
            load_store(&dir).profiles.iter().find(|p| p.id == "work-b").unwrap().api_key,
            ""
        );

        // 单独切换 active
        let resp = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("set_active".into()),
                active_profile: Some("work-a".into()),
                profile: None,
                profiles: None,
            },
        )
        .expect("set active");
        assert_eq!(resp.active_profile, "work-a");

        // 删除当前 active 后自动回落到剩余第一套
        let resp = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("delete".into()),
                active_profile: Some("work-a".into()),
                profile: None,
                profiles: None,
            },
        )
        .expect("delete active");
        assert_eq!(resp.profiles.len(), 1);
        assert_eq!(resp.active_profile, "work-b");

        // 自定义自由字段与 timeout 下限收敛
        let resp = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("upsert".into()),
                active_profile: Some("custom-local".into()),
                profile: Some(AiProfileInput {
                    id: Some("custom-local".into()),
                    name: Some("我的本地模型".into()),
                    provider: Some("ollama".into()),
                    base_url: Some("http://127.0.0.1:19999/v1".into()),
                    model: Some("my-model:latest".into()),
                    api_key: None,
                    timeout_sec: Some(1),
                    allow_empty_key: Some(true),
                    keep_existing_key: None,
                    clear_key: None,
                }),
                profiles: None,
            },
        )
        .expect("custom profile");
        let c = resp.profiles.iter().find(|p| p.id == "custom-local").unwrap();
        assert_eq!(c.name, "我的本地模型");
        assert_eq!(c.model, "my-model:latest");
        assert_eq!(c.timeout_sec, 3);
        assert!(c.allow_empty_key);
        assert!(!c.has_key);
        assert_eq!(resp.active_profile, "custom-local");

        // 错误路径
        assert!(apply_settings(&dir, &SettingsAiRequest::default()).is_err());
        assert!(apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("set_active".into()),
                active_profile: Some("not-exist".into()),
                ..Default::default()
            }
        )
        .is_err());
        assert!(apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("delete".into()),
                active_profile: Some("not-exist".into()),
                ..Default::default()
            }
        )
        .is_err());
        assert!(apply_settings(
            &dir,
            &SettingsAiRequest {
                action: Some("bogus".into()),
                ..Default::default()
            }
        )
        .is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn no_key_calls_degrade_gracefully_without_config_file() {
        let dir = temp_dir("offline");
        let cfg_path = paths::config_toml_path(&dir);

        let v = test_connection(&dir, &AiTestRequest::default()).await;
        assert_eq!(v["ok"], false);
        assert_eq!(v["offline_hint"], true);
        assert_eq!(v["message"], OFFLINE_MESSAGE);
        assert!(!cfg_path.exists());

        let d = diagnose(
            &dir,
            &AiDiagnoseRequest {
                vendor_id: "huawei_vrp".into(),
                raw_echo: "Error: Unrecognized command".into(),
                ..Default::default()
            },
        )
        .await;
        assert_eq!(d["ok"], false);
        assert_eq!(d["offline_hint"], true);
        assert_eq!(d["message"], OFFLINE_MESSAGE);

        let t = translate(
            &dir,
            &AiTranslateRequest {
                source_vendor: "huawei_vrp".into(),
                target_vendor: "cisco_ios".into(),
                source_config: "vlan 10".into(),
                profile_id: None,
            },
        )
        .await;
        assert_eq!(t["ok"], false);
        assert_eq!(t["offline_hint"], true);
        assert_eq!(t["message"], OFFLINE_MESSAGE);
        assert!(!cfg_path.exists());

        // 已保存外部服务商但 Key 为空：同样离线降级
        apply_settings(
            &dir,
            &SettingsAiRequest {
                action: None,
                active_profile: Some("ext".into()),
                profile: Some(input_full("ext", "https://api.example.com/v1", "custom-model", None)),
                profiles: None,
            },
        )
        .expect("save empty-key external profile");
        assert!(cfg_path.exists());

        let v = test_connection(&dir, &AiTestRequest::default()).await;
        assert_eq!(v["offline_hint"], true);
        let d = diagnose(&dir, &AiDiagnoseRequest::default()).await;
        assert_eq!(d["offline_hint"], true);
        let t = translate(&dir, &AiTranslateRequest::default()).await;
        assert_eq!(t["offline_hint"], true);

        assert!(should_offline(&AiProfile {
            api_key: String::new(),
            allow_empty_key: false,
            base_url: "https://api.deepseek.com/v1".into(),
            ..Default::default()
        }));
        assert!(!should_offline(&AiProfile {
            api_key: String::new(),
            allow_empty_key: false,
            base_url: "http://127.0.0.1:11434/v1".into(),
            ..Default::default()
        }));
        assert!(!should_offline(&AiProfile {
            api_key: String::new(),
            allow_empty_key: false,
            base_url: "http://localhost:8080/v1".into(),
            ..Default::default()
        }));
        assert!(!should_offline(&AiProfile {
            api_key: String::new(),
            allow_empty_key: true,
            base_url: "https://api.example.com/v1".into(),
            ..Default::default()
        }));
        assert!(should_offline(&AiProfile {
            api_key: String::new(),
            allow_empty_key: false,
            base_url: String::new(),
            ..Default::default()
        }));

        let _ = fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn ai_endpoints_end_to_end_with_mock_openai_server() {
        let dir = temp_dir("e2e");
        let (base_url, state, handle) = spawn_mock_server().await;

        let saved = apply_settings(
            &dir,
            &SettingsAiRequest {
                action: None,
                active_profile: Some("mock".into()),
                profile: Some(input_full("mock", &base_url, "mock-model", Some(DUMMY_KEY))),
                profiles: None,
            },
        )
        .expect("save mock profile");
        assert_eq!(saved.active_profile, "mock");

        // 1) POST /api/ai/test（使用已存 active profile）
        let v = test_connection(&dir, &AiTestRequest::default()).await;
        assert_eq!(v["ok"], true, "test response: {v}");
        assert!(v["latency_ms"].is_u64());
        assert_eq!(v["model"], "mock-model");
        assert!(v["reply_preview"]
            .as_str()
            .unwrap_or("")
            .contains("连接测试成功"));
        assert!(v.get("offline_hint").is_none());
        {
            let captured = state.captured.lock().unwrap();
            let last = captured.last().expect("captured test request");
            assert_eq!(
                last.authorization.as_deref(),
                Some(format!("Bearer {DUMMY_KEY}").as_str())
            );
        }

        // 1b) profile_id 显式指定 + 表单覆盖 model
        let v = test_connection(
            &dir,
            &AiTestRequest {
                profile_id: Some("mock".into()),
                model: Some("override-model".into()),
                ..Default::default()
            },
        )
        .await;
        assert_eq!(v["ok"], true);
        assert_eq!(v["model"], "override-model");

        // 1c) 仅临时表单参数
        let v = test_connection(
            &dir,
            &AiTestRequest {
                base_url: Some(base_url.clone()),
                model: Some("adhoc-model".into()),
                api_key: Some(DUMMY_KEY.into()),
                timeout_sec: Some(5),
                ..Default::default()
            },
        )
        .await;
        assert_eq!(v["ok"], true);
        assert_eq!(v["model"], "adhoc-model");

        // 2) POST /api/ai/diagnose：敏感回显必须先脱敏再发送
        let raw_echo = format!(
            "sysname SW1\npassword Switch@2027\nSN: IND202701018899\n00e0-fc12-3456 192.168.10.88\n% Unrecognized command found at '^' position."
        );
        let d = diagnose(
            &dir,
            &AiDiagnoseRequest {
                vendor_id: "huawei_vrp".into(),
                raw_echo,
                verify_report: Some(json!({
                    "all_effective": false,
                    "missing_items": [{ "command": "vlan 200", "reason": "回显缺失" }]
                })),
                help_output: "display vlan 200".into(),
                profile_id: None,
            },
        )
        .await;
        assert_eq!(d["ok"], true, "diagnose response: {d}");
        assert_eq!(d["summary"], "VLAN 200 尚未提交生效");
        assert_eq!(d["causes"].as_array().unwrap().len(), 2);
        let cmds = d["suggested_commands"].as_array().expect("suggested list");
        assert_eq!(cmds.len(), 2);
        assert_eq!(cmds[0]["command"], "display vlan 200");
        assert_eq!(cmds[1]["command"], "commit");
        assert!(cmds
            .iter()
            .all(|c| c["require_human_confirm"] == true));
        assert_eq!(d["require_human_confirm"], true);
        assert_eq!(d["next_steps"].as_array().unwrap().len(), 2);
        {
            let captured = state.captured.lock().unwrap();
            let last = captured.last().expect("captured diagnose request");
            for raw in [
                "Switch@2027",
                "IND202701018899",
                "00e0-fc12-3456",
                "192.168.10.88",
            ] {
                assert!(
                    !last.body.contains(raw),
                    "diagnose prompt leaked sensitive value: {raw}"
                );
            }
            assert!(last.body.contains("<REDACTED_SECRET>"));
            assert!(last.body.contains("<REDACTED_SN>"));
            assert!(last.body.contains("<REDACTED_MAC>"));
            assert!(last.body.contains("<REDACTED_IP>"));
            assert_eq!(
                last.authorization.as_deref(),
                Some(format!("Bearer {DUMMY_KEY}").as_str())
            );
        }

        // 3) POST /api/ai/translate：密钥脱敏后翻译
        let t = translate(
            &dir,
            &AiTranslateRequest {
                source_vendor: "huawei_vrp".into(),
                target_vendor: "cisco_ios".into(),
                source_config: "sysname SW1\npassword Switch@2027\nvlan 200\n description TEST\n".into(),
                profile_id: Some("mock".into()),
            },
        )
        .await;
        assert_eq!(t["ok"], true, "translate response: {t}");
        assert_eq!(t["source_vendor"], "huawei_vrp");
        assert_eq!(t["target_vendor"], "cisco_ios");
        assert!(t["translated_config"]
            .as_str()
            .unwrap_or("")
            .contains("vlan 200"));
        assert!(!t["notes"].as_array().unwrap().is_empty());
        assert!(!t["warnings"].as_array().unwrap().is_empty());
        assert_eq!(t["require_human_confirm"], true);
        {
            let captured = state.captured.lock().unwrap();
            let last = captured.last().expect("captured translate request");
            assert!(!last.body.contains("Switch@2027"));
            assert!(last.body.contains("<REDACTED_SECRET>"));
        }

        // 4) 错误响应中的 Key / Bearer 绝不回显
        let err_base = base_url.replace("/v1", "/error");
        let v = test_connection(
            &dir,
            &AiTestRequest {
                base_url: Some(err_base),
                model: Some("mock-model".into()),
                api_key: Some(DUMMY_KEY.into()),
                timeout_sec: Some(5),
                ..Default::default()
            },
        )
        .await;
        assert_eq!(v["ok"], false);
        let err_text = v["error"].as_str().unwrap_or("");
        assert!(err_text.contains("HTTP 500"), "error text: {err_text}");
        assert!(!err_text.contains(DUMMY_KEY), "error leaked key: {err_text}");
        assert!(
            !err_text.contains(&format!("Bearer {DUMMY_KEY}")),
            "error leaked bearer: {err_text}"
        );
        assert!(err_text.contains("<REDACTED_TOKEN>"));

        // 5) 不存在的 profile_id 返回结构化错误
        let v = test_connection(
            &dir,
            &AiTestRequest {
                profile_id: Some("not-exist".into()),
                ..Default::default()
            },
        )
        .await;
        assert_eq!(v["ok"], false);
        assert!(v["error"].as_str().unwrap_or("").contains("未找到"));

        handle.abort();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn version_comparison_and_offline_update_response_shape() {
        assert!(is_newer_version("v1.2.0", "0.1.0"));
        assert!(is_newer_version("0.2.0", "0.1.0"));
        assert!(is_newer_version("0.1.1", "0.1.0"));
        assert!(is_newer_version("1.0", "0.9.9"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(!is_newer_version("0.0.9", "0.1.0"));
        assert!(!is_newer_version("nightly", "0.1.0"));
        assert!(is_newer_version("0.2.0-beta.1", "0.1.0"));

        let offline = update_offline_response("0.1.0");
        assert_eq!(offline["ok"], true);
        assert_eq!(offline["has_update"], false);
        assert_eq!(offline["offline"], true);
        assert_eq!(offline["current_version"], "0.1.0");
        assert_eq!(offline["repo_url"], REPO_URL);
        assert_eq!(
            offline["message"],
            "离线或暂无公开 Release，本地全部功能正常可用"
        );
    }
}
