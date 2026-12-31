use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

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

use crate::{paths, plans, vendors};

#[derive(RustEmbed)]
#[folder = "../frontend/"]
struct FrontendAssets;

#[derive(Clone)]
pub struct AppState {
    pub data_dir: PathBuf,
    pub mode: String,
    pub version: String,
    pub url: Arc<String>,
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
        }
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
}
