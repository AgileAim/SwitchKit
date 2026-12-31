use std::net::SocketAddr;
use std::path::PathBuf;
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
use crate::{apply, discover, paths, plans, vendors};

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
}

fn json_error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({ "ok": false, "error": message.into() }))).into_response()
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
    };
    let result = apply::run_apply(&vendor, &options, transport.as_deref_mut()).await;
    if let Some(t) = transport.as_mut() {
        let _ = t.close().await;
    }

    match result {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => (StatusCode::OK, Json(v)).into_response(),
            Err(e) => json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("序列化下发报告失败: {e}"),
            ),
        },
        Err(msg) => {
            if msg.contains("必须提供") || msg.contains("列表为空") {
                json_error(StatusCode::BAD_REQUEST, msg)
            } else {
                json_error(StatusCode::BAD_GATEWAY, msg)
            }
        }
    }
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

    fn test_state() -> AppState {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .to_path_buf();
        AppState {
            data_dir: root,
            mode: "web".into(),
            version: "0.1.0".into(),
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
}
