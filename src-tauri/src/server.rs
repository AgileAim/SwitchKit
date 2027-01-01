use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rust_embed::RustEmbed;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::transport::mock::MockTransport;
use crate::transport::serial::{self, SerialTransport};
use crate::transport::ssh::{SshConnectOptions, SshTransport};
use crate::transport::SwitchTransport;
use crate::vendors::VendorPack;
use crate::{ai, apply, device_config, discover, imports, ops, paths, plans, portable, vendors};

#[derive(RustEmbed)]
#[folder = "../frontend/"]
struct FrontendAssets;

#[derive(Clone)]
pub struct AppState {
    pub data_dir: PathBuf,
    pub mode: String,
    pub version: String,
    pub url: Arc<String>,
    pub webview2_version: Option<String>,
}

#[derive(Deserialize)]
struct PlanQuery {
    file: String,
}

#[derive(Deserialize)]
struct SavePlanRequest {
    file: String,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    plan: Option<Value>,
}

#[derive(Deserialize)]
struct DeletePlanRequest {
    file: String,
}

async fn api_health(State(state): State<AppState>) -> impl IntoResponse {
    let plan_list = plans::list_plans(&paths::plans_dir(&state.data_dir));
    let vendor_res = vendors::load_vendors(&paths::vendors_dir(&state.data_dir));
    let webview2_available = state.webview2_version.is_some();
    let compat_mode = state.mode == "web" && !webview2_available;
    let compat_notice = if compat_mode {
        Some(format!(
            "当前系统未检测到 WebView2 Runtime，已自动切换为纯浏览器兼容模式（{}），全部功能可正常使用。",
            state.url.as_str()
        ))
    } else {
        None
    };
    Json(json!({
        "ok": true,
        "name": "SwitchKit v2",
        "version": state.version,
        "mode": state.mode,
        "url": state.url.as_str(),
        "data_dir": state.data_dir.display().to_string(),
        "plans_count": plan_list.files.len(),
        "vendors_count": vendor_res.vendors.len(),
        "vendor_errors": vendor_res.errors,
        "webview2_available": webview2_available,
        "webview2_version": state.webview2_version,
        "compat_mode": compat_mode,
        "compat_notice": compat_notice,
    }))
}

async fn api_plans_get(State(state): State<AppState>) -> impl IntoResponse {
    let res = plans::list_plans(&paths::plans_dir(&state.data_dir));
    Json(res)
}

async fn api_plan_get(
    State(state): State<AppState>,
    Query(q): Query<PlanQuery>,
) -> impl IntoResponse {
    match plans::read_plan(&paths::plans_dir(&state.data_dir), &q.file) {
        Ok((file, text, _doc)) => (StatusCode::OK, Json(json!({ "ok": true, "file": file, "text": text }))),
        Err(err) => (StatusCode::BAD_REQUEST, Json(json!({ "ok": false, "error": err }))),
    }
}

async fn api_plan_save(
    State(state): State<AppState>,
    Json(payload): Json<SavePlanRequest>,
) -> impl IntoResponse {
    let raw_text = match (payload.text, payload.plan) {
        (Some(t), _) => t,
        (None, Some(obj)) => match serde_json::to_string_pretty(&obj) {
            Ok(s) => s,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "ok": false, "error": format!("序列化规划失败: {e}") })),
                );
            }
        },
        (None, None) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": "缺少 text 或 plan 字段" })),
            );
        }
    };

    match plans::save_plan(&paths::plans_dir(&state.data_dir), &payload.file, &raw_text) {
        Ok(file) => (StatusCode::OK, Json(json!({ "ok": true, "file": file }))),
        Err(err) => (StatusCode::BAD_REQUEST, Json(json!({ "ok": false, "error": err }))),
    }
}

async fn api_plan_delete(
    State(state): State<AppState>,
    Json(payload): Json<DeletePlanRequest>,
) -> impl IntoResponse {
    match plans::delete_plan(&paths::plans_dir(&state.data_dir), &payload.file) {
        Ok(file) => (StatusCode::OK, Json(json!({ "ok": true, "file": file }))),
        Err(err) => (StatusCode::BAD_REQUEST, Json(json!({ "ok": false, "error": err }))),
    }
}

async fn api_vendors_get(State(state): State<AppState>) -> impl IntoResponse {
    let res = vendors::load_vendors(&paths::vendors_dir(&state.data_dir));
    Json(json!({
        "ok": res.errors.is_empty(),
        "vendors": res.vendors,
        "errors": res.errors,
        "count": res.vendors.len(),
    }))
}

async fn api_open_browser(State(state): State<AppState>) -> impl IntoResponse {
    let target = state.url.as_str().to_string();
    match open::that(&target) {
        Ok(()) => (StatusCode::OK, Json(json!({ "ok": true, "url": target }))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": format!("拉起系统浏览器失败: {e}"), "url": target })),
        ),
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
struct TransportFields {
    #[serde(default)]
    transport: Option<String>,
    #[serde(default)]
    mock: Option<bool>,
    #[serde(default)]
    mock_scenario: Option<String>,
    #[serde(default)]
    port_name: Option<String>,
    #[serde(default)]
    baud: Option<u32>,
    #[serde(default)]
    bauds: Option<Vec<u32>>,
    #[serde(default)]
    host: Option<String>,
    #[serde(default)]
    port: Option<u16>,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    password: Option<String>,
    #[serde(default)]
    timeout_ms: Option<u64>,
}

#[derive(Deserialize)]
struct ProbeRequest {
    #[serde(flatten)]
    fields: TransportFields,
}

#[derive(Deserialize)]
struct DiscoverRequest {
    #[serde(flatten)]
    fields: TransportFields,
    #[serde(default)]
    extra_readonly_cmds: Vec<String>,
    #[serde(default)]
    sanitize: Option<bool>,
}

#[derive(Deserialize)]
struct ApplyRequest {
    #[serde(flatten)]
    fields: TransportFields,
    #[serde(default)]
    vendor_id: String,
    #[serde(default)]
    commands: Vec<String>,
    #[serde(default)]
    auto_activate: bool,
    #[serde(default)]
    dry_run: bool,
    #[serde(default, alias = "uiLang")]
    lang: Option<String>,
}

#[derive(Deserialize)]
struct HealthcheckApiRequest {
    #[serde(flatten)]
    fields: TransportFields,
    #[serde(default, alias = "vendorId")]
    vendor_id: Option<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    keyword: Option<String>,
    #[serde(default, alias = "uiLang")]
    lang: Option<String>,
}

#[derive(Deserialize, Default)]
struct DiffApiRequest {
    #[serde(default, alias = "beforeText")]
    before_text: Option<String>,
    #[serde(default, alias = "afterText")]
    after_text: Option<String>,
    #[serde(default, alias = "beforeFile")]
    before_file: Option<String>,
    #[serde(default, alias = "afterFile")]
    after_file: Option<String>,
}

#[derive(Deserialize)]
struct DownloadQuery {
    kind: String,
    file: String,
}

fn json_error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({ "ok": false, "error": message.into() }))).into_response()
}

fn persist_output_json(data_dir: &Path, name: &str, value: &Value) {
    let out_dir = paths::output_dir(data_dir);
    if fs::create_dir_all(&out_dir).is_err() {
        return;
    }
    if let Ok(text) = serde_json::to_string_pretty(value) {
        let _ = fs::write(out_dir.join(name), text);
    }
}

fn validate_download_file(kind: &str, file: &str) -> Result<String, String> {
    let name = file.trim();
    if name.is_empty() {
        return Err("缺少 file 参数".to_string());
    }
    if name.len() > 200 {
        return Err("文件名过长".to_string());
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") || name.contains(':') {
        return Err("文件名包含非法路径字符".to_string());
    }
    if name.starts_with('.')
        || name
            .chars()
            .any(|c| c.is_control() || matches!(c, '*' | '?' | '"' | '<' | '>' | '|'))
    {
        return Err("文件名非法".to_string());
    }
    let lower = name.to_ascii_lowercase();
    let allowed = match kind {
        "portable" => lower.ends_with(".json"),
        "config" => lower.ends_with(".cfg") || lower.ends_with(".txt"),
        "template" => lower.ends_with(".xlsx"),
        _ => lower.ends_with(".zip"),
    };
    if !allowed {
        let msg = match kind {
            "portable" => "仅允许下载 .json 便携设置文件",
            "config" => "仅允许下载 .cfg 或 .txt 配置文件",
            "template" => "仅允许下载 .xlsx 模板文件",
            _ => "仅允许下载 .zip 压缩包",
        };
        return Err(msg.to_string());
    }
    let stem_ok = Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    if !stem_ok {
        return Err("文件名非法".to_string());
    }
    let mut comps = Path::new(name).components();
    match (comps.next(), comps.next()) {
        (Some(std::path::Component::Normal(_)), None) => Ok(name.to_string()),
        _ => Err("文件名非法".to_string()),
    }
}

async fn build_transport(
    fields: &TransportFields,
    vendor: Option<&VendorPack>,
    default_mock: bool,
    allow_none: bool,
) -> Result<Option<Box<dyn SwitchTransport>>, (StatusCode, String)> {
    let kind = fields
        .transport
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    if kind == "serial" || (kind.is_empty() && fields.port_name.is_some()) {
        let port_name = fields
            .port_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| (StatusCode::BAD_REQUEST, "缺少 port_name".to_string()))?;
        let baud = fields.baud.unwrap_or(9600);
        let timeout = Duration::from_millis(fields.timeout_ms.unwrap_or(4000).max(200));
        let mut t = SerialTransport::open(&port_name, baud, timeout)
            .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
        if let Some(v) = vendor {
            t = t.set_paging(v.paging.more_patterns.clone(), v.paging.continue_key.clone());
        }
        return Ok(Some(Box::new(t)));
    }

    if kind == "ssh" || (kind.is_empty() && fields.host.is_some()) {
        let host = fields
            .host
            .clone()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| (StatusCode::BAD_REQUEST, "缺少 host".to_string()))?;
        let opts = SshConnectOptions {
            host,
            port: fields.port.unwrap_or(22),
            username: fields.username.clone().unwrap_or_default(),
            password: fields.password.clone().unwrap_or_default(),
            timeout_ms: fields.timeout_ms.unwrap_or(8000),
        };
        let mut t = SshTransport::connect(&opts)
            .await
            .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
        if let Some(v) = vendor {
            t = t.set_paging(v.paging.more_patterns.clone(), v.paging.continue_key.clone());
        }
        return Ok(Some(Box::new(t)));
    }

    let want_mock = kind == "mock"
        || fields.mock == Some(true)
        || (kind.is_empty() && fields.mock_scenario.is_some())
        || (default_mock && kind.is_empty() && fields.mock != Some(false));
    if want_mock {
        let t = MockTransport::from_name(fields.mock_scenario.as_deref());
        return Ok(Some(Box::new(t)));
    }

    if !kind.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("不支持的传输层类型: {kind}"),
        ));
    }
    if allow_none {
        Ok(None)
    } else {
        Err((
            StatusCode::BAD_REQUEST,
            "缺少有效传输层参数（mock / serial port_name / ssh host）".to_string(),
        ))
    }
}

async fn api_ports() -> Response {
    match serial::list_serial_ports() {
        Ok(ports) => (StatusCode::OK, Json(json!({ "ok": true, "ports": ports }))).into_response(),
        Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_probe(Json(req): Json<ProbeRequest>) -> Response {
    let fields = &req.fields;
    let kind = fields
        .transport
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let is_serial = kind == "serial" || (kind.is_empty() && fields.port_name.is_some());
    let is_ssh = kind == "ssh" || (kind.is_empty() && fields.host.is_some());

    if is_serial {
        let Some(port_name) = fields.port_name.clone().filter(|s| !s.trim().is_empty()) else {
            return json_error(StatusCode::BAD_REQUEST, "缺少 port_name");
        };
        let bauds: Vec<u32> = match (&fields.bauds, fields.baud) {
            (Some(list), _) if !list.is_empty() => list.clone(),
            (_, Some(b)) => vec![b],
            _ => serial::default_candidate_bauds(),
        };
        let timeout_ms = fields.timeout_ms.unwrap_or(1500).clamp(200, 15_000);
        let port_for_task = port_name.clone();
        let bauds_for_task = bauds.clone();
        let probe = tokio::task::spawn_blocking(move || {
            serial::probe_serial_port(
                &port_for_task,
                &bauds_for_task,
                Duration::from_millis(timeout_ms),
            )
        })
        .await;
        return match probe {
            Ok(Ok(res)) => (StatusCode::OK, Json(json!({
                "ok": true,
                "transport": "serial",
                "port": res.port,
                "baud": res.baud,
                "prompt": res.prompt,
            })))
            .into_response(),
            Ok(Err(e)) => json_error(StatusCode::BAD_GATEWAY, e.to_string()),
            Err(e) => json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("串口探测任务失败: {e}"),
            ),
        };
    }

    if is_ssh {
        let Some(host) = fields.host.clone().filter(|s| !s.trim().is_empty()) else {
            return json_error(StatusCode::BAD_REQUEST, "缺少 host");
        };
        let opts = SshConnectOptions {
            host,
            port: fields.port.unwrap_or(22),
            username: fields.username.clone().unwrap_or_default(),
            password: fields.password.clone().unwrap_or_default(),
            timeout_ms: fields.timeout_ms.unwrap_or(8000),
        };
        return match SshTransport::connect(&opts).await {
            Ok(mut t) => {
                let prompt = t.probe_prompt().await.ok().flatten();
                let _ = t.close().await;
                (StatusCode::OK, Json(json!({
                    "ok": true,
                    "transport": "ssh",
                    "host": opts.host,
                    "port": opts.port,
                    "prompt": prompt,
                })))
                .into_response()
            }
            Err(e) => json_error(StatusCode::BAD_GATEWAY, e.to_string()),
        };
    }

    if kind.is_empty()
        || kind == "mock"
        || fields.mock == Some(true)
        || fields.mock_scenario.is_some()
    {
        let t = MockTransport::from_name(fields.mock_scenario.as_deref());
        return (StatusCode::OK, Json(json!({
            "ok": true,
            "transport": "mock",
            "mock_scenario": t.scenario_name(),
            "baud": null,
            "prompt": t.current_prompt(),
        })))
        .into_response();
    }

    json_error(StatusCode::BAD_REQUEST, format!("不支持的传输层类型: {kind}"))
}

async fn api_discover(State(state): State<AppState>, Json(req): Json<DiscoverRequest>) -> Response {
    for cmd in &req.extra_readonly_cmds {
        if let Err(reason) = discover::assert_readonly_cmd(cmd) {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "ok": false,
                    "blocked": true,
                    "blocked_command": cmd,
                    "block_reason": reason,
                    "error": format!("只读护栏拦截额外探测命令 '{}': {}", cmd, reason),
                })),
            )
                .into_response();
        }
    }

    let vendor_res = vendors::load_vendors(&paths::vendors_dir(&state.data_dir));
    let mut transport = match build_transport(&req.fields, None, true, false).await {
        Ok(Some(t)) => t,
        Ok(None) => return json_error(StatusCode::BAD_REQUEST, "缺少有效传输层参数"),
        Err((status, msg)) => return json_error(status, msg),
    };
    let sanitize = req.sanitize.unwrap_or(true);
    let result = discover::discover_device(
        transport.as_mut(),
        &vendor_res.vendors,
        &req.extra_readonly_cmds,
        sanitize,
    )
    .await;
    let _ = transport.close().await;

    match result {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(mut v) => {
                if let Some(obj) = v.as_object_mut() {
                    obj.insert("ok".to_string(), json!(true));
                }
                persist_output_json(&state.data_dir, "latest_discover.json", &v);
                (StatusCode::OK, Json(v)).into_response()
            }
            Err(e) => json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("序列化探测结果失败: {e}"),
            ),
        },
        Err(msg) => {
            if msg.contains("只读护栏拦截") {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "ok": false, "blocked": true, "error": msg })),
                )
                    .into_response()
            } else {
                json_error(StatusCode::BAD_GATEWAY, msg)
            }
        }
    }
}

async fn api_apply(State(state): State<AppState>, Json(req): Json<ApplyRequest>) -> Response {
    let vendor_id = req.vendor_id.trim().to_string();
    if vendor_id.is_empty() {
        return json_error(StatusCode::BAD_REQUEST, "缺少 vendor_id");
    }
    let vendor_res = vendors::load_vendors(&paths::vendors_dir(&state.data_dir));
    let Some(vendor) = vendor_res.vendors.iter().find(|v| v.id == vendor_id).cloned() else {
        return json_error(
            StatusCode::BAD_REQUEST,
            format!("未找到品牌方言: {vendor_id}"),
        );
    };

    let mut transport = match build_transport(&req.fields, Some(&vendor), false, req.dry_run).await
    {
        Ok(t) => t,
        Err((status, msg)) => return json_error(status, msg),
    };

    let options = apply::ApplyOptions {
        vendor_id: vendor.id.clone(),
        commands: req.commands,
        auto_activate: req.auto_activate,
        dry_run: req.dry_run,
        lang: req.lang,
    };
    let result = apply::run_apply(&vendor, &options, transport.as_deref_mut()).await;
    if let Some(t) = transport.as_mut() {
        let _ = t.close().await;
    }

    match result {
        Ok(report) => {
            let dry_run = report.dry_run;
            let (before_backup_file, after_backup_file) = if dry_run {
                (None, None)
            } else {
                ops::diff::save_apply_snapshots(
                    &paths::backups_dir(&state.data_dir),
                    &report.vendor_id,
                    report.before_cfg.as_deref(),
                    report.after_cfg.as_deref(),
                )
                .unwrap_or((None, None))
            };
            match serde_json::to_value(&report) {
                Ok(mut v) => {
                    if let Some(obj) = v.as_object_mut() {
                        obj.insert(
                            "before_backup_file".to_string(),
                            json!(before_backup_file),
                        );
                        obj.insert(
                            "after_backup_file".to_string(),
                            json!(after_backup_file),
                        );
                    }
                    if !dry_run {
                        persist_output_json(&state.data_dir, "latest_apply.json", &v);
                    }
                    (StatusCode::OK, Json(v)).into_response()
                }
                Err(e) => json_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("序列化下发报告失败: {e}"),
                ),
            }
        }
        Err(msg) => {
            if msg.contains("必须提供") || msg.contains("列表为空") {
                json_error(StatusCode::BAD_REQUEST, msg)
            } else {
                json_error(StatusCode::BAD_GATEWAY, msg)
            }
        }
    }
}

async fn api_healthcheck(
    State(state): State<AppState>,
    Json(req): Json<HealthcheckApiRequest>,
) -> Response {
    let vendor_id = req
        .vendor_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("huawei_vrp")
        .to_string();
    let vendor_res = vendors::load_vendors(&paths::vendors_dir(&state.data_dir));
    let Some(vendor) = vendor_res.vendors.iter().find(|v| v.id == vendor_id).cloned() else {
        return json_error(
            StatusCode::BAD_REQUEST,
            format!("未找到品牌方言: {vendor_id}"),
        );
    };

    let mut transport = match build_transport(&req.fields, Some(&vendor), true, false).await {
        Ok(Some(t)) => t,
        Ok(None) => return json_error(StatusCode::BAD_REQUEST, "缺少有效传输层参数"),
        Err((status, msg)) => return json_error(status, msg),
    };

    let hc_req = ops::healthcheck::HealthcheckRequest {
        vendor_id: vendor.id.clone(),
        categories: req.categories,
        keyword: req.keyword,
        lang: req.lang,
    };
    let result = ops::healthcheck::run_healthcheck(transport.as_mut(), &vendor_res.vendors, &hc_req).await;
    let _ = transport.close().await;

    match result {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => {
                ops::healthcheck::persist_latest_healthcheck(&state.data_dir, &report);
                (StatusCode::OK, Json(v)).into_response()
            }
            Err(e) => json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("序列化体检报告失败: {e}"),
            ),
        },
        Err(msg) => {
            if msg.contains("只读护栏") || msg.contains("体检分类") || msg.contains("品牌方言") {
                json_error(StatusCode::BAD_REQUEST, msg)
            } else {
                json_error(StatusCode::BAD_GATEWAY, msg)
            }
        }
    }
}

async fn api_backups(State(state): State<AppState>) -> Response {
    let backups = ops::diff::list_backups(&paths::backups_dir(&state.data_dir));
    let count = backups.len();
    (
        StatusCode::OK,
        Json(json!({
            "ok": true,
            "backups": backups,
            "files": backups,
            "count": count,
        })),
    )
        .into_response()
}

fn resolve_diff_side(
    backups_dir: &Path,
    inline_text: Option<String>,
    file_name: Option<String>,
    label: &str,
) -> Result<String, String> {
    if let Some(text) = inline_text {
        return Ok(text);
    }
    if let Some(name) = file_name {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(format!("{label} 文件名为空"));
        }
        return ops::diff::read_backup_file(backups_dir, trimmed);
    }
    Err(format!("缺少 {label}（需提供正文或备份文件名）"))
}

async fn api_diff(State(state): State<AppState>, Json(req): Json<DiffApiRequest>) -> Response {
    let backups_dir = paths::backups_dir(&state.data_dir);
    let before = match resolve_diff_side(
        &backups_dir,
        req.before_text,
        req.before_file,
        "before_text/before_file",
    ) {
        Ok(t) => t,
        Err(e) => return json_error(StatusCode::BAD_REQUEST, e),
    };
    let after = match resolve_diff_side(
        &backups_dir,
        req.after_text,
        req.after_file,
        "after_text/after_file",
    ) {
        Ok(t) => t,
        Err(e) => return json_error(StatusCode::BAD_REQUEST, e),
    };
    let report = ops::diff::compute_diff(&before, &after);
    match serde_json::to_value(&report) {
        Ok(mut v) => {
            if let Some(obj) = v.as_object_mut() {
                obj.insert("ok".to_string(), json!(true));
            }
            (StatusCode::OK, Json(v)).into_response()
        }
        Err(e) => json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("序列化 Diff 结果失败: {e}"),
        ),
    }
}

async fn api_preflight(Json(req): Json<ops::preflight::PreflightRequest>) -> Response {
    let report = ops::preflight::run_preflight(&req);
    match serde_json::to_value(&report) {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("序列化预检结果失败: {e}"),
        ),
    }
}

async fn api_export_handover(
    State(state): State<AppState>,
    Json(req): Json<ops::handover::HandoverRequest>,
) -> Response {
    match ops::handover::export_handover_zip(&state.data_dir, &req) {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_handover_preview(
    State(state): State<AppState>,
    Json(req): Json<ops::handover::HandoverRequest>,
) -> Response {
    match ops::handover::preview_handover_html(&state.data_dir, &req) {
        Ok((project, html)) => (
            StatusCode::OK,
            Json(json!({
                "ok": true,
                "project": project,
                "html": html,
            })),
        )
            .into_response(),
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_export_feedback(
    State(state): State<AppState>,
    Json(req): Json<ops::feedback::FeedbackRequest>,
) -> Response {
    match ops::feedback::export_feedback_zip(&state.data_dir, &req) {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_download(
    State(state): State<AppState>,
    Query(q): Query<DownloadQuery>,
) -> Response {
    let kind = q.kind.trim().to_ascii_lowercase();
    let (sub, default_name, content_type): (&str, &str, &str) = match kind.as_str() {
        "handover" => ("handover", "download.zip", "application/zip"),
        "feedback" => ("feedback", "download.zip", "application/zip"),
        "portable" => (
            "portable",
            "settings.json",
            "application/json; charset=utf-8",
        ),
        "config" => ("config", "device-config.cfg", "text/plain; charset=utf-8"),
        "template" => (
            "template",
            "SwitchKit-Import-Template.xlsx",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        _ => {
            return json_error(
                StatusCode::BAD_REQUEST,
                "kind 仅支持 handover、feedback、portable、config 或 template",
            )
        }
    };
    let safe_name = match validate_download_file(&kind, &q.file) {
        Ok(name) => name,
        Err(e) => return json_error(StatusCode::BAD_REQUEST, e),
    };
    let path = paths::output_dir(&state.data_dir).join(sub).join(&safe_name);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return json_error(StatusCode::NOT_FOUND, "下载文件不存在");
        }
        Err(e) => {
            return json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("读取下载文件失败: {e}"),
            );
        }
    };
    let encoded = ops::url_encode_component(&safe_name);
    let has_non_ascii = safe_name.chars().any(|c| !c.is_ascii());
    let ascii_fallback = if has_non_ascii {
        default_name.to_string()
    } else {
        safe_name.replace('"', "_")
    };
    let disposition = format!(
        "attachment; filename=\"{ascii_fallback}\"; filename*=UTF-8''{encoded}"
    );
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_DISPOSITION, disposition)
        .header(header::CONTENT_LENGTH, bytes.len().to_string())
        .body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

#[derive(Debug, Deserialize, Default)]
struct ImportPreviewRequest {
    #[serde(default)]
    files: Vec<imports::ImportFileInput>,
    #[serde(default)]
    overrides: std::collections::HashMap<String, String>,
}

async fn api_import_preview(Json(req): Json<ImportPreviewRequest>) -> Response {
    match imports::preview_import_with_overrides(&req.files, &req.overrides) {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_import_template(State(state): State<AppState>) -> Response {
    let dir = paths::output_dir(&state.data_dir).join("template");
    if let Err(e) = fs::create_dir_all(&dir) {
        return json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("创建模板输出目录失败: {e}"),
        );
    }
    let file_name = "SwitchKit-Import-Template.xlsx".to_string();
    let path = dir.join(&file_name);
    let bytes = match imports::build_import_template_xlsx() {
        Ok(b) => b,
        Err(e) => return json_error(StatusCode::INTERNAL_SERVER_ERROR, e),
    };
    if let Err(e) = fs::write(&path, &bytes) {
        return json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("写入导入模板失败: {e}"),
        );
    }
    (
        StatusCode::OK,
        Json(json!({
            "ok": true,
            "file_name": file_name,
            "size_bytes": bytes.len(),
            "sheets": ["设备清单", "VLAN规划", "端口映射"],
            "download_url": format!("/api/download?kind=template&file={}", ops::url_encode_component(&file_name)),
        })),
    )
        .into_response()
}

#[derive(Debug, Deserialize, Default)]
struct PortableExportApiRequest {
    #[serde(default)]
    ui: portable::PortableUi,
}

async fn api_settings_portable_export(
    State(state): State<AppState>,
    Json(req): Json<PortableExportApiRequest>,
) -> Response {
    match portable::export_portable_settings(&state.data_dir, &req.ui) {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_settings_portable_import(
    State(state): State<AppState>,
    Json(req): Json<portable::PortableImportRequest>,
) -> Response {
    match portable::import_portable_settings(&state.data_dir, &req) {
        Ok((applied, _file)) => {
            let ai_resp = ai::get_settings(&state.data_dir);
            let lang_en = req
                .settings
                .as_ref()
                .and_then(|v| v.pointer("/ui/lang"))
                .and_then(|v| v.as_str())
                == Some("en");
            let message = if lang_en {
                format!(
                    "Imported portable settings: {} profile(s) added, {} updated, {} local key(s) preserved",
                    applied.profiles_added, applied.profiles_updated, applied.keys_preserved
                )
            } else {
                format!(
                    "已导入便携设置：新增 {} 个配置、更新 {} 个配置，保留本地密钥 {} 个",
                    applied.profiles_added, applied.profiles_updated, applied.keys_preserved
                )
            };
            (
                StatusCode::OK,
                Json(json!({
                    "ok": true,
                    "message": message,
                    "profiles_added": applied.profiles_added,
                    "profiles_updated": applied.profiles_updated,
                    "keys_preserved": applied.keys_preserved,
                    "keys_imported": applied.keys_imported,
                    "active_profile": applied.active_profile,
                    "update_source": applied.update_source,
                    "update_mirror": applied.update_mirror,
                    "ui": applied.ui,
                    "ai_settings": ai_resp,
                })),
            )
                .into_response()
        }
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Debug, Deserialize, Default)]
struct DeviceConfigImportApiRequest {
    #[serde(default, alias = "deviceName")]
    device_name: String,
    #[serde(default, alias = "fileName")]
    file_name: String,
    #[serde(default)]
    content: String,
    #[serde(default)]
    ext: String,
    #[serde(default)]
    lang: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct DeviceConfigExportApiRequest {
    #[serde(default, alias = "deviceName")]
    device_name: String,
    #[serde(default)]
    content: String,
    #[serde(default)]
    ext: String,
    #[serde(default, alias = "sourceLabel")]
    source_label: String,
}

fn api_lang_en(lang: &Option<String>) -> bool {
    lang.as_deref()
        .map(|l| l.trim().to_ascii_lowercase().starts_with("en"))
        .unwrap_or(false)
}

async fn api_device_config_import(
    State(state): State<AppState>,
    Json(req): Json<DeviceConfigImportApiRequest>,
) -> Response {
    let import_req = device_config::DeviceConfigImportRequest {
        device_name: req.device_name,
        file_name: req.file_name,
        content: req.content,
        ext: req.ext,
    };
    match device_config::import_device_config(&state.data_dir, &import_req) {
        Ok(mut res) => {
            if api_lang_en(&req.lang) {
                res.lang = "en".to_string();
                if let Some(diff) = res.diff.as_ref() {
                    let compared = diff
                        .get("compared_file")
                        .and_then(|v| v.as_str())
                        .unwrap_or("-");
                    let added = diff.pointer("/stats/added").and_then(|v| v.as_u64()).unwrap_or(0);
                    let removed = diff.pointer("/stats/removed").and_then(|v| v.as_u64()).unwrap_or(0);
                    let unchanged = diff.pointer("/stats/unchanged").and_then(|v| v.as_u64()).unwrap_or(0);
                    res.diff_summary = format!(
                        "Baseline vs {compared}: +{added} added / -{removed} removed / {unchanged} unchanged"
                    );
                } else {
                    res.diff_summary =
                        "Saved as Diff baseline; no other snapshot available to compare".to_string();
                }
            }
            (StatusCode::OK, Json(res)).into_response()
        }
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_device_config_export(
    State(state): State<AppState>,
    Json(req): Json<DeviceConfigExportApiRequest>,
) -> Response {
    let export_req = device_config::DeviceConfigExportRequest {
        device_name: req.device_name,
        content: req.content,
        ext: req.ext,
        source_label: req.source_label,
    };
    match device_config::export_device_config(&state.data_dir, &export_req) {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_settings_ai_get(State(state): State<AppState>) -> Response {
    (StatusCode::OK, Json(ai::get_settings(&state.data_dir))).into_response()
}

async fn api_settings_ai_save(
    State(state): State<AppState>,
    Json(req): Json<ai::SettingsAiRequest>,
) -> Response {
    match ai::apply_settings(&state.data_dir, &req) {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_ai_test(
    State(state): State<AppState>,
    Json(req): Json<ai::AiTestRequest>,
) -> Response {
    let v = ai::test_connection(&state.data_dir, &req).await;
    (StatusCode::OK, Json(v)).into_response()
}

async fn api_ai_diagnose(
    State(state): State<AppState>,
    Json(req): Json<ai::AiDiagnoseRequest>,
) -> Response {
    let v = ai::diagnose(&state.data_dir, &req).await;
    (StatusCode::OK, Json(v)).into_response()
}

async fn api_ai_plan(
    State(state): State<AppState>,
    Json(req): Json<ai::AiPlanRequest>,
) -> Response {
    let v = ai::generate_plan(&state.data_dir, &req).await;
    (StatusCode::OK, Json(v)).into_response()
}

#[derive(Debug, Deserialize, Default)]
struct AiInvestigateApiRequest {
    #[serde(flatten)]
    fields: TransportFields,
    #[serde(flatten)]
    inner: ai::AiInvestigateRequest,
}

async fn api_ai_investigate(
    State(state): State<AppState>,
    Json(req): Json<AiInvestigateApiRequest>,
) -> Response {
    if req.inner.symptom.trim().is_empty() {
        return (
            StatusCode::OK,
            Json(json!({ "ok": false, "error": "请填写故障现象描述" })),
        )
            .into_response();
    }
    if ai::is_offline_for_profile(&state.data_dir, req.inner.profile_id.as_deref()) {
        return (StatusCode::OK, Json(ai::offline_response())).into_response();
    }

    let vendors_dir = paths::vendors_dir(&state.data_dir);
    let vendor_list = vendors::load_vendors(&vendors_dir).vendors;
    let vendor = if req.inner.vendor_id.trim().is_empty() {
        None
    } else {
        vendor_list
            .into_iter()
            .find(|v| v.id == req.inner.vendor_id.trim())
    };

    let mut transport = match build_transport(&req.fields, vendor.as_ref(), true, false).await {
        Ok(Some(t)) => t,
        Ok(None) => return json_error(StatusCode::BAD_REQUEST, "缺少有效设备连接参数"),
        Err((status, msg)) => return json_error(status, msg),
    };

    let v = ai::investigate(
        &state.data_dir,
        &req.inner,
        transport.as_mut(),
        vendor.as_ref(),
    )
    .await;
    let _ = transport.close().await;
    (StatusCode::OK, Json(v)).into_response()
}

async fn api_ai_translate(
    State(state): State<AppState>,
    Json(req): Json<ai::AiTranslateRequest>,
) -> Response {
    let v = ai::translate(&state.data_dir, &req).await;
    (StatusCode::OK, Json(v)).into_response()
}

#[derive(Deserialize, Default)]
struct UpdateCheckQuery {
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    mirror: Option<String>,
}

async fn api_settings_update_get(State(state): State<AppState>) -> Response {
    (StatusCode::OK, Json(ai::get_update_settings(&state.data_dir))).into_response()
}

async fn api_settings_update_save(
    State(state): State<AppState>,
    Json(req): Json<ai::UpdateSettingsRequest>,
) -> Response {
    match ai::save_update_settings(&state.data_dir, &req) {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(e) => json_error(StatusCode::BAD_REQUEST, e),
    }
}

async fn api_update_check(
    State(state): State<AppState>,
    Query(q): Query<UpdateCheckQuery>,
) -> Response {
    let v = ai::check_update(
        &state.data_dir,
        q.source.as_deref(),
        q.mirror.as_deref(),
    )
    .await;
    (StatusCode::OK, Json(v)).into_response()
}

async fn static_handler(uri: Uri) -> Response {
    let raw_path = uri.path().trim_start_matches('/');
    if raw_path.starts_with("api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": "Not Found" })),
        )
            .into_response();
    }

    let lookup = if raw_path.is_empty() { "index.html" } else { raw_path };
    let file = FrontendAssets::get(lookup).or_else(|| FrontendAssets::get("index.html"));

    match file {
        Some(content) => {
            let mime = mime_guess::from_path(if FrontendAssets::get(lookup).is_some() {
                lookup
            } else {
                "index.html"
            })
            .first_or_octet_stream();
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime.as_ref())
                .body(Body::from(content.data.into_owned()))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
        }
        None => (StatusCode::NOT_FOUND, "Embedded frontend assets missing").into_response(),
    }
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(api_health))
        .route("/api/plans", get(api_plans_get).post(api_plan_save))
        .route("/api/plan", get(api_plan_get).post(api_plan_save))
        .route("/api/plan/delete", post(api_plan_delete))
        .route("/api/vendors", get(api_vendors_get))
        .route("/api/open-browser", post(api_open_browser))
        .route("/api/ports", get(api_ports))
        .route("/api/probe", post(api_probe))
        .route("/api/discover", post(api_discover))
        .route("/api/apply", post(api_apply))
        .route("/api/healthcheck", post(api_healthcheck))
        .route("/api/backups", get(api_backups))
        .route("/api/diff", post(api_diff))
        .route("/api/preflight", post(api_preflight))
        .route("/api/export-handover", post(api_export_handover))
        .route("/api/handover/preview", post(api_handover_preview))
        .route("/api/export-feedback", post(api_export_feedback))
        .route("/api/feedback/export", post(api_export_feedback))
        .route("/api/download", get(api_download))
        .route(
            "/api/settings/ai",
            get(api_settings_ai_get).post(api_settings_ai_save),
        )
        .route(
            "/api/settings/update",
            get(api_settings_update_get).post(api_settings_update_save),
        )
        .route("/api/import/preview", post(api_import_preview))
        .route("/api/import/template", get(api_import_template))
        .route(
            "/api/settings/portable/export",
            post(api_settings_portable_export),
        )
        .route(
            "/api/settings/portable/import",
            post(api_settings_portable_import),
        )
        .route("/api/device-config/import", post(api_device_config_import))
        .route("/api/device-config/export", post(api_device_config_export))
        .route("/api/ai/test", post(api_ai_test))
        .route("/api/ai/plan", post(api_ai_plan))
        .route("/api/ai/investigate", post(api_ai_investigate))
        .route("/api/ai/diagnose", post(api_ai_diagnose))
        .route("/api/ai/translate", post(api_ai_translate))
        .route("/api/update/check", get(api_update_check))
        .fallback(static_handler)
        .with_state(state)
}

pub async fn start_server(
    data_dir: PathBuf,
    mode: String,
    port: u16,
) -> std::io::Result<(SocketAddr, String, JoinHandle<()>)> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    let addr = listener.local_addr()?;
    let url = format!("http://{addr}");
    let state = AppState {
        data_dir,
        mode,
        version: env!("CARGO_PKG_VERSION").to_string(),
        url: Arc::new(url.clone()),
        webview2_version: crate::detect_webview2_version(),
    };
    let app = build_router(state);
    let handle = tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            tracing::error!("HTTP server exited with error: {e}");
        }
    });
    Ok((addr, url, handle))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn copy_dir_recursive(src: &Path, dst: &Path) {
        if !src.is_dir() {
            return;
        }
        let _ = fs::create_dir_all(dst);
        let Ok(entries) = fs::read_dir(src) else {
            return;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let target = dst.join(entry.file_name());
            if p.is_dir() {
                copy_dir_recursive(&p, &target);
            } else {
                let _ = fs::copy(&p, &target);
            }
        }
    }

    fn test_state() -> AppState {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);

        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .to_path_buf();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, Ordering::SeqCst);
        let data_dir = std::env::temp_dir().join(format!(
            "switchkit_server_test_{}_{}_{}",
            std::process::id(),
            nanos,
            seq
        ));
        fs::create_dir_all(&data_dir).expect("create temp data dir");
        copy_dir_recursive(&repo_root.join("vendors"), &data_dir.join("vendors"));
        copy_dir_recursive(&repo_root.join("plans"), &data_dir.join("plans"));
        AppState {
            data_dir,
            mode: "web".into(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            url: Arc::new("http://127.0.0.1:0".into()),
            webview2_version: None,
        }
    }

    async fn post_json(app: Router, uri: &str, body: Value) -> (StatusCode, Value) {
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        call_json(app, req).await
    }

    async fn call_json(app: Router, req: Request<Body>) -> (StatusCode, Value) {
        let resp = app.oneshot(req).await.expect("oneshot ok");
        let status = resp.status();
        let bytes = resp.into_body().collect().await.expect("body").to_bytes();
        let v: Value = serde_json::from_slice(&bytes).expect("valid json");
        (status, v)
    }

    #[tokio::test]
    async fn api_health_plans_vendors_and_static_index() {
        let app = build_router(test_state());

        let (status, health) = call_json(
            app.clone(),
            Request::builder().uri("/api/health").body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(health["ok"], true);
        assert!(health["vendors_count"].as_u64().unwrap_or(0) >= 3);
        assert!(health["plans_count"].as_u64().unwrap_or(0) >= 1);
        assert_eq!(health["webview2_available"], false);
        assert_eq!(health["compat_mode"], true);
        assert!(health["compat_notice"]
            .as_str()
            .unwrap_or("")
            .contains("WebView2"));

        let (status, plans_v) = call_json(
            app.clone(),
            Request::builder().uri("/api/plans").body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(plans_v["ok"], true);
        assert!(!plans_v["slots"].as_array().unwrap().is_empty());

        let (status, vendors_v) = call_json(
            app.clone(),
            Request::builder().uri("/api/vendors").body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(vendors_v["ok"], true);
        assert!(vendors_v["count"].as_u64().unwrap_or(0) >= 3);

        let index_resp = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .expect("index ok");
        assert_eq!(index_resp.status(), StatusCode::OK);
        let html_bytes = index_resp.into_body().collect().await.expect("body").to_bytes();
        let html = String::from_utf8_lossy(&html_bytes);
        assert!(html.contains("SwitchKit v2"));
    }

    #[tokio::test]
    async fn api_health_reports_non_compat_when_webview2_present_or_desktop() {
        let mut web_with_runtime = test_state();
        web_with_runtime.webview2_version = Some("120.0.0.0".to_string());
        let app = build_router(web_with_runtime);
        let (_, health) = call_json(
            app,
            Request::builder().uri("/api/health").body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(health["webview2_available"], true);
        assert_eq!(health["webview2_version"], "120.0.0.0");
        assert_eq!(health["compat_mode"], false);
        assert!(health["compat_notice"].is_null());

        let mut desktop_without_runtime = test_state();
        desktop_without_runtime.mode = "desktop".to_string();
        desktop_without_runtime.webview2_version = None;
        let app = build_router(desktop_without_runtime);
        let (_, health) = call_json(
            app,
            Request::builder().uri("/api/health").body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(health["webview2_available"], false);
        assert_eq!(health["compat_mode"], false);
        assert!(health["compat_notice"].is_null());
    }

    #[tokio::test]
    async fn api_ports_probe_discover_and_apply_endpoints() {
        let app = build_router(test_state());

        let (status, ports_v) = call_json(
            app.clone(),
            Request::builder().uri("/api/ports").body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(ports_v["ok"], true);
        assert!(ports_v["ports"].is_array());

        let (status, probe_v) = post_json(
            app.clone(),
            "/api/probe",
            json!({ "transport": "mock", "mock_scenario": "huawei_two_phase" }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(probe_v["ok"], true);
        assert_eq!(probe_v["transport"], "mock");
        assert_eq!(probe_v["prompt"], "<HW-CORE-01>");

        let (status, disc_v) = post_json(
            app.clone(),
            "/api/discover",
            json!({
                "mock": true,
                "mock_scenario": "unknown_cold_switch",
                "extra_readonly_cmds": ["show version"],
                "sanitize": true
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(disc_v["ok"], true);
        assert_eq!(disc_v["detected_vendor_id"], "generic_cli");
        let steps_text = disc_v["steps"].to_string();
        assert!(!steps_text.contains("IND202701018899"));
        assert!(!steps_text.contains("192.168.88.254"));
        assert!(!steps_text.contains("Swk@2027"));
        assert!(steps_text.contains("<REDACTED_SN>"));
        assert!(steps_text.contains("<REDACTED_IP>"));
        assert!(steps_text.contains("<REDACTED_SECRET>"));

        let (status, blocked_v) = post_json(
            app.clone(),
            "/api/discover",
            json!({
                "mock": true,
                "mock_scenario": "huawei_two_phase",
                "extra_readonly_cmds": ["reboot"]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(blocked_v["ok"], false);
        assert_eq!(blocked_v["blocked_command"], "reboot");
        assert!(blocked_v["error"]
            .as_str()
            .unwrap_or("")
            .contains("只读护栏"));

        let (status, dry_v) = post_json(
            app.clone(),
            "/api/apply",
            json!({
                "vendor_id": "huawei_vrp",
                "commands": ["system-view", "vlan 200", "traffic-policy TP-OFFICE inbound"],
                "dry_run": true,
                "auto_activate": false,
                "mock": true,
                "mock_scenario": "huawei_two_phase"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(dry_v["ok"], true);
        assert_eq!(dry_v["dry_run"], true);
        assert!(dry_v["steps"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["skipped"] == true));
        assert!(!dry_v["activation_suggestions"]
            .as_array()
            .unwrap()
            .is_empty());
        assert!(dry_v["after_cfg"].is_null());

        let (status, apply_v) = post_json(
            app.clone(),
            "/api/apply",
            json!({
                "vendor_id": "huawei_vrp",
                "commands": ["system-view", "vlan 200", "traffic-policy TP-OFFICE inbound"],
                "dry_run": false,
                "auto_activate": false,
                "mock": true,
                "mock_scenario": "huawei_two_phase"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(apply_v["ok"], true);
        assert_eq!(apply_v["dry_run"], false);
        assert_eq!(apply_v["vendor_id"], "huawei_vrp");
        assert_eq!(apply_v["verify_report"]["all_effective"], false);
        assert_eq!(apply_v["verify_report"]["prompt_uncommitted"], true);
        let missing_text = apply_v["verify_report"]["missing_items"].to_string();
        assert!(missing_text.contains("vlan 200"));
        assert!(missing_text.contains("traffic-policy TP-OFFICE inbound"));
        let sugg_text = apply_v["activation_suggestions"].to_string();
        assert!(sugg_text.contains("commit"));
        assert!(sugg_text.contains("save"));

        let (status, bad_vendor_v) = post_json(
            app.clone(),
            "/api/apply",
            json!({
                "vendor_id": "not_exist",
                "commands": ["vlan 200"],
                "mock": true,
                "dry_run": true
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(bad_vendor_v["ok"], false);
    }

    async fn call_raw(app: Router, req: Request<Body>) -> (StatusCode, header::HeaderMap, Vec<u8>) {
        let resp = app.oneshot(req).await.expect("oneshot ok");
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = resp
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes()
            .to_vec();
        (status, headers, bytes)
    }

    fn read_zip_text(archive: &mut zip::ZipArchive<std::io::Cursor<Vec<u8>>>, name: &str) -> String {
        use std::io::Read;
        let mut f = archive.by_name(name).expect("zip entry exists");
        let mut s = String::new();
        f.read_to_string(&mut s).expect("utf8 entry");
        s
    }

    #[tokio::test]
    async fn api_healthcheck_mock_report_and_cache() {
        let state = test_state();
        let app = build_router(state.clone());

        let (status, v) = post_json(
            app.clone(),
            "/api/healthcheck",
            json!({
                "vendor_id": "huawei_vrp",
                "mock": true,
                "mock_scenario": "huawei_two_phase",
                "keyword": "00:E0:FC:12:34:56"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(v["ok"], true);
        assert_eq!(v["vendor_id"], "huawei_vrp");
        assert_eq!(v["overall_status"], "critical");
        assert_eq!(v["sections"].as_array().unwrap().len(), 4);
        assert!(v["summary_counts"]["critical"].as_u64().unwrap() >= 1);
        assert!(v["summary_counts"]["warn"].as_u64().unwrap() >= 1);
        assert!(!v["keyword_hits"].as_array().unwrap().is_empty());
        assert!(v["keyword_hits"][0]["line"]
            .as_str()
            .unwrap_or("")
            .contains("00e0-fc12-3456"));

        let cached = state
            .data_dir
            .join("output")
            .join("latest_healthcheck.json");
        assert!(cached.exists(), "latest_healthcheck.json should be cached");
        let cached_v: Value =
            serde_json::from_str(&fs::read_to_string(&cached).expect("read cache")).expect("json");
        assert_eq!(cached_v["overall_status"], "critical");

        let (status, defaults_v) = post_json(app.clone(), "/api/healthcheck", json!({})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(defaults_v["vendor_id"], "huawei_vrp");
        assert_eq!(defaults_v["sections"].as_array().unwrap().len(), 4);

        let (status, bad_vendor) = post_json(
            app.clone(),
            "/api/healthcheck",
            json!({ "vendor_id": "not_exist_vendor" }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(bad_vendor["ok"], false);

        let (status, bad_cat) = post_json(
            app.clone(),
            "/api/healthcheck",
            json!({ "categories": ["not_a_category"], "mock": true }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(bad_cat["ok"], false);
    }

    #[tokio::test]
    async fn api_apply_snapshots_backups_diff_and_download_security() {
        let state = test_state();
        let app = build_router(state.clone());

        let (status, initial_backups) = call_json(
            app.clone(),
            Request::builder()
                .uri("/api/backups")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(initial_backups["ok"], true);
        assert!(initial_backups["backups"].as_array().unwrap().is_empty());

        let (status, dry_v) = post_json(
            app.clone(),
            "/api/apply",
            json!({
                "vendor_id": "huawei_vrp",
                "commands": ["system-view", "vlan 200", "traffic-policy TP-OFFICE inbound"],
                "dry_run": true,
                "mock": true,
                "mock_scenario": "huawei_two_phase"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(dry_v["dry_run"], true);
        assert!(dry_v["before_backup_file"].is_null());
        assert!(dry_v["after_backup_file"].is_null());
        assert!(!state.data_dir.join("output").join("latest_apply.json").exists());

        let (status, apply_v) = post_json(
            app.clone(),
            "/api/apply",
            json!({
                "vendor_id": "huawei_vrp",
                "commands": ["system-view", "vlan 200", "traffic-policy TP-OFFICE inbound"],
                "dry_run": false,
                "mock": true,
                "mock_scenario": "huawei_two_phase"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(apply_v["ok"], true);
        let before_name = apply_v["before_backup_file"]
            .as_str()
            .expect("before_backup_file string")
            .to_string();
        let after_name = apply_v["after_backup_file"]
            .as_str()
            .expect("after_backup_file string")
            .to_string();
        assert!(before_name.starts_with("huawei_vrp_"));
        assert!(before_name.ends_with("_before.cfg"));
        assert!(after_name.ends_with("_after.cfg"));
        let backups_dir = paths::backups_dir(&state.data_dir);
        assert!(backups_dir.join(&before_name).is_file());
        assert!(backups_dir.join(&after_name).is_file());
        assert!(state.data_dir.join("output").join("latest_apply.json").is_file());

        let (status, backups_v) = call_json(
            app.clone(),
            Request::builder()
                .uri("/api/backups")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(backups_v["ok"], true);
        let list = backups_v["backups"].as_array().unwrap();
        assert!(list.len() >= 2);
        assert!(list.iter().any(|b| b["name"] == before_name.as_str()));
        assert!(list.iter().any(|b| b["name"] == after_name.as_str()));
        assert!(list[0]["size_bytes"].as_u64().unwrap() > 0);
        assert!(list[0]["modified_unix"].as_u64().unwrap() > 0);

        let (status, diff_files_v) = post_json(
            app.clone(),
            "/api/diff",
            json!({ "before_file": before_name, "after_file": after_name }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(diff_files_v["ok"], true);
        assert!(diff_files_v["stats"]["unchanged"].as_u64().unwrap() > 0);
        assert!(diff_files_v["stats"]["added"].as_u64().unwrap() >= 1);
        assert!(!diff_files_v["lines"].as_array().unwrap().is_empty());
        assert!(diff_files_v["unified"]
            .as_str()
            .unwrap_or("")
            .contains("--- before"));

        let (status, diff_text_v) = post_json(
            app.clone(),
            "/api/diff",
            json!({
                "before_text": "sysname SW1\nvlan 10\n",
                "after_text": "sysname SW1\nvlan 10\nvlan 20\n"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(diff_text_v["ok"], true);
        assert_eq!(diff_text_v["stats"]["added"], 1);
        assert_eq!(diff_text_v["stats"]["removed"], 0);
        assert_eq!(diff_text_v["stats"]["unchanged"], 2);
        assert!(diff_text_v["unified"]
            .as_str()
            .unwrap_or("")
            .contains("+vlan 20"));

        for bad_body in [
            json!({ "before_file": "../escape.cfg", "after_file": after_name }),
            json!({ "before_file": before_name }),
            json!({ "before_text": "a" }),
        ] {
            let (status, bad_v) = post_json(app.clone(), "/api/diff", bad_body).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(bad_v["ok"], false);
        }

        for bad_uri in [
            "/api/download?kind=handover&file=..%2Fescape.zip",
            "/api/download?kind=handover&file=..%5Cescape.zip",
            "/api/download?kind=feedback&file=report.txt",
            "/api/download?kind=other&file=report.zip",
            "/api/download?kind=handover&file=.hidden.zip",
        ] {
            let (status, bad_dl) = call_json(
                app.clone(),
                Request::builder().uri(bad_uri).body(Body::empty()).unwrap(),
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "uri={bad_uri}");
            assert_eq!(bad_dl["ok"], false, "uri={bad_uri}");
        }

        let (status, missing_dl) = call_json(
            app.clone(),
            Request::builder()
                .uri("/api/download?kind=handover&file=missing.zip")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(missing_dl["ok"], false);
    }

    #[tokio::test]
    async fn api_preflight_endpoint_flags_risks_and_passes_safe_commands() {
        let app = build_router(test_state());

        let (status, risky) = post_json(
            app.clone(),
            "/api/preflight",
            json!({
                "vendor_id": "cisco_ios",
                "management_vlan": 99,
                "management_ip": "192.168.99.10",
                "commands": [
                    "enable",
                    "configure terminal",
                    "interface GigabitEthernet1/0/48",
                    "switchport trunk allowed vlan 10,20,30"
                ]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(risky["ok"], true);
        assert_eq!(risky["passed"], false);
        assert_eq!(risky["risk_level"], "critical");
        assert_eq!(risky["critical_count"], 1);
        assert_eq!(risky["findings"][0]["rule_id"], "trunk_overwrite_allowed_vlan");
        assert_eq!(risky["findings"][0]["line_index"], 3);

        let (status, mgmt) = post_json(
            app.clone(),
            "/api/preflight",
            json!({
                "vendor_id": "huawei_vrp",
                "managementVlan": 99,
                "managementIp": "192.168.99.10",
                "commands": ["interface Vlanif99", "shutdown"]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(mgmt["passed"], false);
        assert_eq!(mgmt["risk_level"], "critical");
        assert_eq!(mgmt["findings"][0]["rule_id"], "mgmt_interface_shutdown");

        let (status, safe) = post_json(
            app.clone(),
            "/api/preflight",
            json!({
                "vendor_id": "cisco_ios",
                "management_vlan": 99,
                "commands": [
                    "interface GigabitEthernet1/0/2",
                    "switchport mode trunk",
                    "switchport trunk allowed vlan add 30",
                    "display interface brief"
                ]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(safe["ok"], true);
        assert_eq!(safe["passed"], true);
        assert_eq!(safe["risk_level"], "safe");
        assert_eq!(safe["critical_count"], 0);
        assert!(safe["findings"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn api_handover_and_feedback_export_download_end_to_end() {
        let state = test_state();
        let app = build_router(state.clone());

        let (status, _) = post_json(
            app.clone(),
            "/api/discover",
            json!({
                "mock": true,
                "mock_scenario": "huawei_two_phase",
                "sanitize": true
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let (status, _) = post_json(
            app.clone(),
            "/api/healthcheck",
            json!({
                "vendor_id": "huawei_vrp",
                "mock": true,
                "mock_scenario": "huawei_two_phase"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let (status, _) = post_json(
            app.clone(),
            "/api/apply",
            json!({
                "vendor_id": "huawei_vrp",
                "commands": ["system-view", "vlan 200", "traffic-policy TP-OFFICE inbound"],
                "dry_run": false,
                "mock": true,
                "mock_scenario": "huawei_two_phase"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let (status, handover_v) = post_json(
            app.clone(),
            "/api/export-handover",
            json!({
                "plan_file": "plans/plan.example.json",
                "operator": "验收工程师",
                "notes": "端到端验收完成"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(handover_v["ok"], true);
        let handover_file = handover_v["file_name"].as_str().expect("file_name").to_string();
        assert!(!handover_file.starts_with("SwitchKit_"));
        assert!(handover_file.contains("Handover_"));
        assert!(handover_file.ends_with(".zip"));
        assert_eq!(
            handover_v["rel_path"],
            format!("output/handover/{handover_file}")
        );
        let handover_dl = handover_v["download_url"].as_str().expect("download_url");
        assert!(handover_dl.starts_with("/api/download?kind=handover&file="));
        assert!(handover_v["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e == "00_项目竣工验收单.html"));

        let (status, headers, bytes) = call_raw(
            app.clone(),
            Request::builder().uri(handover_dl).body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .contains("application/zip"));
        assert!(headers
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .contains("attachment"));
        assert!(bytes.starts_with(b"PK"));
        let mut archive =
            zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("valid handover zip");
        let names: Vec<String> = archive
            .file_names()
            .map(|n| n.expect("valid zip entry name").into_owned())
            .collect();
        for expected in [
            "00_项目竣工验收单.html",
            "01_项目规划.json",
            "02_配置与Diff/before.cfg",
            "02_配置与Diff/after.cfg",
            "02_配置与Diff/diff.txt",
            "03_只读体检与摸底报告/healthcheck.json",
            "03_只读体检与摸底报告/discover.json",
            "03_只读体检与摸底报告/verify_report.json",
        ] {
            assert!(names.iter().any(|n| n == expected), "missing {expected}");
        }
        let html = read_zip_text(&mut archive, "00_项目竣工验收单.html");
        assert!(html.contains("验收工程师"));
        assert!(html.contains("示例项目-弱电监控与办公网"));
        assert!(!html.contains("http://"));
        assert!(!html.contains("https://"));
        let health_json: Value = serde_json::from_str(&read_zip_text(
            &mut archive,
            "03_只读体检与摸底报告/healthcheck.json",
        ))
        .expect("healthcheck json");
        assert_eq!(health_json["overall_status"], "critical");
        let discover_json: Value = serde_json::from_str(&read_zip_text(
            &mut archive,
            "03_只读体检与摸底报告/discover.json",
        ))
        .expect("discover json");
        assert_eq!(discover_json["detected_vendor_id"], "huawei_vrp");
        let verify_json: Value = serde_json::from_str(&read_zip_text(
            &mut archive,
            "03_只读体检与摸底报告/verify_report.json",
        ))
        .expect("verify json");
        assert_eq!(verify_json["all_effective"], false);

        let dummy_token = format!("sk-{}", "TEST_DUMMY_PLACEHOLDER");
        let bearer_header = format!("Bearer {}", "TEST_DUMMY_PLACEHOLDER");
        let sensitive_log = format!(
            "SN: IND202701018899 mgmt 192.168.88.254 mac 00e0-fc12-3456 password SuperSecret123 auth {bearer_header} token {dummy_token}\nraw {dummy_token}\nSN: IND202701018899\nmgmt 192.168.88.254\nmac 00e0-fc12-3456"
        );
        let (status, feedback_v) = post_json(
            app.clone(),
            "/api/export-feedback",
            json!({
                "vendor_hint": "huawei_vrp",
                "model_hint": "S5735",
                "issue_note": "现场反馈问题",
                "discover_log": sensitive_log,
                "healthcheck_log": sensitive_log,
                "unapplied_log": sensitive_log
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(feedback_v["ok"], true);
        let feedback_file = feedback_v["file_name"]
            .as_str()
            .expect("feedback file_name")
            .to_string();
        assert!(feedback_file.starts_with("SwitchKit_Feedback_"));
        assert!(feedback_file.ends_with(".zip"));
        let feedback_dl = feedback_v["download_url"].as_str().expect("feedback download_url");
        assert!(feedback_dl.starts_with("/api/download?kind=feedback&file="));

        let (status, headers, bytes) = call_raw(
            app.clone(),
            Request::builder().uri(feedback_dl).body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .contains("application/zip"));
        let mut archive =
            zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("valid feedback zip");
        let names: Vec<String> = archive
            .file_names()
            .map(|n| n.expect("valid zip entry name").into_owned())
            .collect();
        for expected in [
            "00_meta.json",
            "01_discover_sanitized.txt",
            "02_healthcheck_sanitized.txt",
            "03_unapplied_sanitized.txt",
        ] {
            assert!(names.iter().any(|n| n == expected), "missing {expected}");
        }
        let mut all_text = String::new();
        for name in &names {
            all_text.push_str(&read_zip_text(&mut archive, name));
        }
        for secret in [
            dummy_token.as_str(),
            "TEST_DUMMY_PLACEHOLDER",
            "SuperSecret123",
            "192.168.88.254",
            "IND202701018899",
            "00e0-fc12-3456",
        ] {
            assert!(!all_text.contains(secret), "leaked secret {secret}");
        }
        assert!(all_text.contains("<REDACTED_SECRET>"));
        assert!(all_text.contains("<REDACTED_TOKEN>"));
        assert!(all_text.contains("<REDACTED_SN>"));
        assert!(all_text.contains("<REDACTED_IP>"));
        assert!(all_text.contains("<REDACTED_MAC>"));

        let (status, alias_v) = post_json(
            app.clone(),
            "/api/feedback/export",
            json!({ "issue_note": "alias 导出测试" }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(alias_v["ok"], true);
        assert!(alias_v["download_url"]
            .as_str()
            .unwrap_or("")
            .starts_with("/api/download?kind=feedback&file="));
    }

    #[tokio::test]
    async fn api_ai_settings_offline_calls_and_update_check() {
        let state = test_state();
        let app = build_router(state.clone());
        let config_path = state.data_dir.join("config.toml");

        let (status, settings_v) = call_json(
            app.clone(),
            Request::builder()
                .uri("/api/settings/ai")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(settings_v["ok"], true);
        assert_eq!(settings_v["config_exists"], false);
        assert!(settings_v["profiles"].as_array().unwrap().is_empty());
        assert_eq!(settings_v["presets"].as_array().unwrap().len(), 7);
        assert!(!config_path.exists(), "GET must not create config.toml");

        let (status, test_offline) = post_json(app.clone(), "/api/ai/test", json!({})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(test_offline["ok"], false);
        assert_eq!(test_offline["offline_hint"], true);
        assert_eq!(test_offline["message"], ai::OFFLINE_MESSAGE);
        assert!(!config_path.exists());

        let (status, diag_offline) = post_json(
            app.clone(),
            "/api/ai/diagnose",
            json!({
                "vendor_id": "huawei_vrp",
                "raw_echo": "sysname SW1 password SuperSecret123",
                "help_output": "Commands:"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(diag_offline["offline_hint"], true);
        assert_eq!(diag_offline["ok"], false);

        let (status, trans_offline) = post_json(
            app.clone(),
            "/api/ai/translate",
            json!({
                "source_vendor": "huawei_vrp",
                "target_vendor": "cisco_ios",
                "source_config": "sysname SW1\nvlan 10\n"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(trans_offline["offline_hint"], true);
        assert_eq!(trans_offline["ok"], false);

        let (status, plan_offline) = post_json(
            app.clone(),
            "/api/ai/plan",
            json!({
                "requirement": "规划 2 台交换机与办公监控 VLAN",
                "default_vendor": "huawei_vrp"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(plan_offline["offline_hint"], true);
        assert_eq!(plan_offline["ok"], false);

        let (status, inv_offline) = post_json(
            app.clone(),
            "/api/ai/investigate",
            json!({
                "mock": true,
                "mock_scenario": "huawei_two_phase",
                "vendor_id": "huawei_vrp",
                "symptom": "3 楼监控画面卡顿",
                "max_steps": 3
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(inv_offline["offline_hint"], true);
        assert_eq!(inv_offline["ok"], false);
        assert!(!config_path.exists());

        let dummy_key = "TEST_DUMMY_PLACEHOLDER";
        let (status, saved_v) = post_json(
            app.clone(),
            "/api/settings/ai",
            json!({
                "action": "upsert",
                "profile": {
                    "id": "work-a",
                    "name": "测试配置A",
                    "provider": "custom",
                    "base_url": "https://ai.example.invalid/v1",
                    "model": "demo-model",
                    "api_key": dummy_key,
                    "timeout_sec": 30,
                    "allow_empty_key": false
                }
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(saved_v["ok"], true);
        assert_eq!(saved_v["config_exists"], true);
        assert_eq!(saved_v["active_profile"], "work-a");
        assert_eq!(saved_v["profiles"].as_array().unwrap().len(), 1);
        assert_eq!(saved_v["profiles"][0]["has_key"], true);
        assert_eq!(saved_v["profiles"][0]["key_masked"], "****LDER");
        assert!(!saved_v.to_string().contains(dummy_key));
        assert!(config_path.is_file(), "config.toml stored in temp data dir");

        let (status, reloaded_v) = call_json(
            app.clone(),
            Request::builder()
                .uri("/api/settings/ai")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reloaded_v["config_exists"], true);
        assert_eq!(reloaded_v["profiles"][0]["has_key"], true);
        assert_eq!(reloaded_v["profiles"][0]["key_masked"], "****LDER");
        assert!(!reloaded_v.to_string().contains(dummy_key));

        let (status, second_v) = post_json(
            app.clone(),
            "/api/settings/ai",
            json!({
                "action": "upsert",
                "profile": {
                    "id": "work-b",
                    "name": "本地配置B",
                    "provider": "custom",
                    "base_url": "http://127.0.0.1:9/v1",
                    "model": "local-model",
                    "api_key": "SECOND_TEST_PLACEHOLDER",
                    "allow_empty_key": true
                }
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(second_v["ok"], true);
        assert_eq!(second_v["profiles"].as_array().unwrap().len(), 2);
        assert!(!second_v.to_string().contains("SECOND_TEST_PLACEHOLDER"));

        let (status, active_v) = post_json(
            app.clone(),
            "/api/settings/ai",
            json!({ "action": "set_active", "active_profile": "work-b" }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(active_v["active_profile"], "work-b");

        let (status, deleted_v) = post_json(
            app.clone(),
            "/api/settings/ai",
            json!({ "action": "delete", "profile": { "id": "work-a" } }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(deleted_v["profiles"].as_array().unwrap().len(), 1);
        assert_eq!(deleted_v["active_profile"], "work-b");

        let (status, bad_action) = post_json(
            app.clone(),
            "/api/settings/ai",
            json!({ "action": "unknown_action" }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(bad_action["ok"], false);

        let (status, update_v) = call_json(
            app.clone(),
            Request::builder()
                .uri("/api/update/check")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(update_v["ok"], true);
        assert_eq!(update_v["current_version"], state.version.as_str());
        assert_eq!(update_v["repo_url"], ai::REPO_URL);
        assert!(update_v["has_update"].is_boolean());
        assert!(update_v["offline"].is_boolean());
        assert!(!update_v["message"].as_str().unwrap_or("").is_empty());
    }

    #[tokio::test]
    async fn api_import_template_and_preview_roundtrip() {
        let state = test_state();
        let app = build_router(state.clone());

        let (status, tpl_v) = call_json(
            app.clone(),
            Request::builder()
                .uri("/api/import/template")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(tpl_v["ok"], true);
        assert_eq!(tpl_v["file_name"], "SwitchKit-Import-Template.xlsx");
        let dl_url = tpl_v["download_url"].as_str().expect("template download url");
        let (status, headers, bytes) = call_raw(
            app.clone(),
            Request::builder()
                .uri(dl_url)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .contains("spreadsheetml"));
        assert!(bytes.starts_with(b"PK"));
        assert!(bytes.len() > 1000);

        // 通过 /api/import/preview 重新解析刚下载的模板
        let b64 = ops::encode_base64(&bytes);
        let (status, preview) = post_json(
            app.clone(),
            "/api/import/preview",
            json!({
                "files": [{ "name": "template.xlsx", "data_base64": b64 }]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(preview["ok"], true);
        let tables = preview["tables"].as_array().unwrap();
        assert_eq!(tables.len(), 3);
        let types: Vec<&str> = tables
            .iter()
            .map(|t| t["sheet_type"].as_str().unwrap_or(""))
            .collect();
        assert_eq!(types, vec!["devices", "vlans", "ports"]);
        assert_eq!(tables[0]["row_count"], 2);
        assert_eq!(tables[1]["row_count"], 2);
        assert_eq!(tables[2]["row_count"], 2);
        assert_eq!(tables[0]["records"][0]["hostname"], "CORE-SW1");
        assert_eq!(tables[1]["records"][0]["name"], "OFFICE");
        assert_eq!(tables[2]["records"][0]["type"], "trunk");

        // 空文件列表与非法 base64 均返回 400
        let (status, empty_v) = post_json(app.clone(), "/api/import/preview", json!({ "files": [] })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(empty_v["ok"], false);
        let (status, bad_v) = post_json(
            app.clone(),
            "/api/import/preview",
            json!({ "files": [{ "name": "bad.xlsx", "data_base64": "!!!not-base64!!!" }] }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(bad_v["ok"], false);
    }

    #[tokio::test]
    async fn api_portable_settings_export_import_redaction_roundtrip() {
        let state = test_state();
        let app = build_router(state.clone());
        let secret = "SERVER_TEST_SECRET_KEY_4321";
        let (status, saved_v) = post_json(
            app.clone(),
            "/api/settings/ai",
            json!({
                "action": "upsert",
                "active_profile": "portable-a",
                "profile": {
                    "id": "portable-a",
                    "name": "配置A",
                    "provider": "custom",
                    "base_url": "https://ai.example.invalid/v1",
                    "model": "demo-model",
                    "api_key": secret,
                    "timeout_sec": 25,
                    "allow_empty_key": false
                }
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(saved_v["profiles"][0]["has_key"], true);

        let (status, export_v) = post_json(
            app.clone(),
            "/api/settings/portable/export",
            json!({
                "ui": {
                    "lang": "en",
                    "theme": "dark",
                    "log_highlight": false,
                    "custom_snippets": { "huawei_vrp": [{ "label": "碎", "command": "display clock" }] },
                    "handover_meta": { "client_name": "甲方A", "show_footer_brand": false }
                }
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(export_v["ok"], true);
        assert_eq!(export_v["profile_count"], 1);
        let export_text = export_v.to_string();
        assert!(!export_text.contains(secret), "export response must not leak api key");
        assert!(!export_text.contains("api_key"));
        let content = export_v["content"].as_str().expect("export content");
        assert!(!content.contains(secret));
        let file_name = export_v["file_name"].as_str().unwrap();
        assert!(file_name.starts_with("SwitchKit-Settings-"));
        assert!(file_name.ends_with(".json"));
        let dl_url = export_v["download_url"].as_str().unwrap();
        assert!(dl_url.starts_with("/api/download?kind=portable&file="));
        let (status, headers, dl_bytes) = call_raw(
            app.clone(),
            Request::builder().uri(dl_url).body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .contains("application/json"));
        assert_eq!(String::from_utf8_lossy(&dl_bytes), content);

        // 覆盖下载 kind 校验：portable 只允许 .json
        let (status, bad_dl) = call_json(
            app.clone(),
            Request::builder()
                .uri("/api/download?kind=portable&file=evil.zip")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(bad_dl["ok"], false);

        // 导入回本地：密钥字段为空，必须保留本地密钥
        let (status, import_v) = post_json(
            app.clone(),
            "/api/settings/portable/import",
            json!({ "settings": serde_json::from_str::<Value>(content).unwrap() }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(import_v["ok"], true);
        assert_eq!(import_v["profiles_updated"], 1);
        assert_eq!(import_v["keys_preserved"], 1);
        assert_eq!(import_v["ui"]["theme"], "dark");
        assert_eq!(import_v["ui"]["lang"], "en");
        assert!(!import_v.to_string().contains(secret));
        let ai_after = ai::load_store(&state.data_dir);
        let profile = ai_after
            .profiles
            .iter()
            .find(|p| p.id == "portable-a")
            .unwrap();
        assert_eq!(profile.api_key, secret, "empty imported key must keep local key");
        assert_eq!(profile.model, "demo-model");
        assert_eq!(profile.timeout_sec, 25);
        assert_eq!(ai_after.active_profile, "portable-a");
    }

    #[tokio::test]
    async fn api_device_config_import_and_export_roundtrip() {
        let state = test_state();
        let app = build_router(state.clone());

        let (status, export_v) = post_json(
            app.clone(),
            "/api/device-config/export",
            json!({
                "device_name": "CORE-SW1",
                "content": "system-view\nvlan 200\n",
                "ext": "cfg",
                "source_label": "命令脚本"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(export_v["ok"], true);
        let file_name = export_v["file_name"].as_str().unwrap();
        assert!(file_name.starts_with("CORE-SW1_"));
        assert!(file_name.ends_with(".cfg"));
        let dl_url = export_v["download_url"].as_str().unwrap();
        assert!(dl_url.starts_with("/api/download?kind=config&file="));
        let (status, headers, bytes) = call_raw(
            app.clone(),
            Request::builder().uri(dl_url).body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .starts_with("text/plain"));
        assert_eq!(String::from_utf8_lossy(&bytes), "system-view\nvlan 200\n");

        // 导入本地设备配置作为基线
        let (status, import_v) = post_json(
            app.clone(),
            "/api/device-config/import",
            json!({
                "device_name": "CORE-SW1",
                "file_name": "CORE-SW1-old.cfg",
                "content": "system-view\nvlan 100\n",
                "ext": "cfg"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(import_v["ok"], true);
        assert_eq!(import_v["lines"], 2);
        assert!(import_v["baseline_file"]
            .as_str()
            .unwrap()
            .starts_with("baseline_"));
        let baseline_file = import_v["baseline_file"].as_str().unwrap().to_string();
        assert!(state
            .data_dir
            .join("backups")
            .join(&baseline_file)
            .is_file());

        // 再次导入，应与已有快照产生 Diff 预览
        let (status, import2) = post_json(
            app.clone(),
            "/api/device-config/import",
            json!({
                "device_name": "CORE-SW1",
                "file_name": "CORE-SW1-new.cfg",
                "content": "system-view\nvlan 100\nvlan 200\n",
                "ext": "txt"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(import2["ok"], true);
        assert!(import2["diff"].is_object(), "diff preview expected");
        assert_eq!(import2["diff"]["stats"]["added"], 1);
        assert!(import2["diff_summary"].as_str().unwrap().contains("+1"));

        // 空配置被拒绝
        let (status, bad_v) = post_json(
            app.clone(),
            "/api/device-config/import",
            json!({ "device_name": "SW", "content": "   " }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(bad_v["ok"], false);
    }
}
