//! The HTTP surface: axum routes over the store, the rules from the core.
//!
//! The router is a value, so tests drive it without a socket (`oneshot`), and the binary in
//! `main.rs` only parses flags and binds it.

use axum::extract::{Path, State};
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sporvaerk_core::station_depth;
use sporvaerk_geom::{BinSpec, Pocket, build_bin};
use sporvaerk_store::{Station, Store, StoreError};
use std::path::{Component, PathBuf};
use std::sync::{Arc, Mutex};

/// Shared state: the sqlite connection behind a mutex. Queries are short and synchronous, so
/// one connection under a mutex is simpler than a pool and cannot deadlock across awaits.
#[derive(Clone)]
pub struct AppState {
    pub store: Arc<Mutex<Store>>,
}

impl AppState {
    pub fn new(store: Store) -> Self {
        Self {
            store: Arc::new(Mutex::new(store)),
        }
    }
}

/// One error type for the surface; every store failure maps to a status here, once.
#[derive(Debug)]
pub enum ApiError {
    NotFound(String),
    Conflict(String),
    Internal(String),
}

impl From<StoreError> for ApiError {
    fn from(err: StoreError) -> Self {
        match err {
            StoreError::NotFound(id) => ApiError::NotFound(format!("no tool with id {id}")),
            other => ApiError::Internal(other.to_string()),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            ApiError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            ApiError::Conflict(m) => (StatusCode::CONFLICT, m),
            ApiError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
        };
        (status, Json(serde_json::json!({ "error": msg }))).into_response()
    }
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    tools: usize,
}

async fn health(State(state): State<AppState>) -> Result<Json<Health>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    Ok(Json(Health {
        status: "ok",
        tools: store.list_tools()?.len(),
    }))
}

#[derive(Deserialize)]
pub struct CreateTool {
    name: String,
    thickness_mm: Option<f64>,
}

async fn create_tool(
    State(state): State<AppState>,
    Json(body): Json<CreateTool>,
) -> Result<(StatusCode, Json<sporvaerk_store::Tool>), ApiError> {
    if body.name.trim().is_empty() {
        return Err(ApiError::Conflict("name must not be empty".into()));
    }
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    let tool = store.create_tool(body.name.trim(), body.thickness_mm)?;
    Ok((StatusCode::CREATED, Json(tool)))
}

async fn list_tools(
    State(state): State<AppState>,
) -> Result<Json<Vec<sporvaerk_store::Tool>>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    Ok(Json(store.list_tools()?))
}

async fn get_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<sporvaerk_store::Tool>, ApiError> {
    let store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    Ok(Json(store.get_tool(id)?))
}

async fn delete_tool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    if store.delete_tool(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(format!("no tool with id {id}")))
    }
}

#[derive(Deserialize, Serialize)]
pub struct StationIn {
    pub u: f64,
    pub thickness_mm: f64,
}

#[derive(Deserialize)]
pub struct SetProfile {
    pub stations: Vec<StationIn>,
    /// Depth step in millimetres: 0.1 for a printer, 1-2 for foam. Defaults to 0.1.
    #[serde(default = "default_step")]
    pub step_mm: f64,
}

fn default_step() -> f64 {
    0.1
}

/// The response carries the depths the core rule derived, so a caller can show them without
/// re-implementing the rule.
#[derive(Serialize)]
pub struct ProfileResponse {
    pub tool: sporvaerk_store::Tool,
    pub step_mm: f64,
    pub t_max: f64,
    pub depths: Vec<f64>,
}

async fn set_profile(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<SetProfile>,
) -> Result<Json<ProfileResponse>, ApiError> {
    if body.step_mm < 0.0 {
        return Err(ApiError::Conflict("step_mm must not be negative".into()));
    }
    let stations: Vec<Station> = body
        .stations
        .iter()
        .map(|s| Station {
            u: s.u,
            thickness_mm: s.thickness_mm,
        })
        .collect();
    let t_max = stations
        .iter()
        .map(|s| s.thickness_mm)
        .fold(0.0_f64, f64::max);
    let depths: Vec<f64> = stations
        .iter()
        .map(|s| {
            station_depth(
                &sporvaerk_core::ThicknessStation {
                    u: s.u,
                    thickness_mm: s.thickness_mm,
                },
                t_max,
                body.step_mm,
            )
        })
        .collect();
    let mut store = state
        .store
        .lock()
        .map_err(|_| ApiError::Internal("store lock poisoned".into()))?;
    let tool = store.replace_stations(id, &stations)?;
    Ok(Json(ProfileResponse {
        tool,
        step_mm: body.step_mm,
        t_max,
        depths,
    }))
}

/// A bin to generate: the spec plus the pockets to cut.
#[derive(Deserialize)]
pub struct GenerateBin {
    #[serde(flatten)]
    pub spec: BinSpec,
    #[serde(default)]
    pub pockets: Vec<Pocket>,
}

/// Generate a Gridfinity bin and return it as a binary STL. The headers carry what was
/// proven about the solid: its volume, its triangle count and whether the mesh is closed.
async fn generate_bin(Json(body): Json<GenerateBin>) -> Result<Response, ApiError> {
    if body.spec.grid_x <= 0.0 || body.spec.grid_y <= 0.0 || body.spec.height_units <= 0.0 {
        return Err(ApiError::Conflict(
            "grid_x, grid_y and height_units must be positive".into(),
        ));
    }
    let bin =
        build_bin(&body.spec, &body.pockets).map_err(|e| ApiError::Internal(e.to_string()))?;
    let stl = bin.stl().map_err(|e| ApiError::Internal(e.to_string()))?;
    let headers = [
        ("content-type", "model/stl".to_string()),
        ("x-sporvaerk-volume-mm3", format!("{:.4}", bin.volume())),
        ("x-sporvaerk-triangles", bin.num_tri().to_string()),
        ("x-sporvaerk-watertight", bin.is_watertight().to_string()),
    ];
    let mut res = stl.into_response();
    for (k, v) in headers {
        if let Ok(name) = axum::http::HeaderName::from_bytes(k.as_bytes())
            && let Ok(value) = axum::http::HeaderValue::from_str(&v)
        {
            res.headers_mut().insert(name, value);
        }
    }
    Ok(res)
}

/// The API routes. Split out so the server can add a UI on top of them.
pub fn api_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/tools", get(list_tools).post(create_tool))
        .route("/api/tools/{id}", get(get_tool).delete(delete_tool))
        .route("/api/tools/{id}/thickness-profile", post(set_profile))
        .route("/api/bins/generate", post(generate_bin))
        .with_state(state)
}

/// The router without a UI: `/health` plus the tools resource.
pub fn router(state: AppState) -> Router {
    api_router(state)
}

/// The router with the built UI served at `/`: a file from `ui_dir` when the path names one,
/// else `index.html` (SPA fallback) for a navigation, but never for `/api` or `/health` —
/// an unknown API path stays a 404 JSON error rather than silently answering with HTML.
pub fn router_with_ui(state: AppState, ui_dir: PathBuf) -> Router {
    let api = api_router(state);
    Router::new()
        .fallback(move |method: axum::http::Method, uri: Uri| {
            let dir = ui_dir.clone();
            async move { serve_ui(&dir, &method, &uri).await }
        })
        .with_state(())
        .merge(api)
}

/// Resolve a request path to a file inside `dir`, refusing `..` and absolute components.
fn safe_join(dir: &PathBuf, path: &str) -> Option<PathBuf> {
    let rel = path.trim_start_matches('/');
    if rel.is_empty() {
        return Some(dir.join("index.html"));
    }
    let mut out = PathBuf::from(dir);
    for part in std::path::Path::new(rel).components() {
        match part {
            Component::Normal(seg) => out.push(seg),
            _ => return None,
        }
    }
    Some(out)
}

async fn serve_ui(dir: &PathBuf, method: &axum::http::Method, uri: &Uri) -> Response {
    if *method != axum::http::Method::GET && *method != axum::http::Method::HEAD {
        return (StatusCode::METHOD_NOT_ALLOWED, "method not allowed").into_response();
    }
    let path = uri.path();
    if path.starts_with("/api/") || path == "/api" {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "not found" })),
        )
            .into_response();
    }
    let candidate = match safe_join(dir, path) {
        Some(p) => p,
        None => return (StatusCode::BAD_REQUEST, "bad path").into_response(),
    };
    // A file that exists: serve it. A navigation (no extension): index.html.
    let file = if candidate.is_file() {
        candidate
    } else if !path.rsplit('/').next().unwrap_or("").contains('.') {
        dir.join("index.html")
    } else {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    };
    match tokio::fs::read(&file).await {
        Ok(bytes) => {
            let ct = match file.extension().and_then(|e| e.to_str()) {
                Some("html") => "text/html; charset=utf-8",
                Some("js") => "text/javascript; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                Some("json") => "application/json",
                Some("svg") => "image/svg+xml",
                Some("png") => "image/png",
                Some("ico") => "image/x-icon",
                Some("woff2") => "font/woff2",
                Some("stl") => "model/stl",
                _ => "application/octet-stream",
            };
            ([("content-type", ct)], bytes).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn app() -> Router {
        let store = Store::open_in_memory().unwrap();
        router(AppState::new(store))
    }

    async fn send(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(match body {
                Some(v) => Body::from(v.to_string()),
                None => Body::empty(),
            })
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json = if bytes.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, json)
    }

    #[tokio::test]
    async fn health_reports_ok_and_the_tool_count() {
        let app = app();
        let (status, json) = send(&app, "GET", "/health", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "ok");
        assert_eq!(json["tools"], 0);

        send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "Bahco" })),
        )
        .await;
        let (_, json) = send(&app, "GET", "/health", None).await;
        assert_eq!(json["tools"], 1);
    }

    #[tokio::test]
    async fn a_tool_is_created_listed_read_and_deleted() {
        let app = app();
        let (status, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "Bahco 2101G-160", "thickness_mm": 20.0 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let id = created["id"].as_i64().unwrap();

        let (_, list) = send(&app, "GET", "/api/tools", None).await;
        assert_eq!(list.as_array().unwrap().len(), 1);

        let (status, read) = send(&app, "GET", &format!("/api/tools/{id}"), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(read["name"], "Bahco 2101G-160");
        assert_eq!(read["thickness_mm"], 20.0);

        let (status, _) = send(&app, "DELETE", &format!("/api/tools/{id}"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);

        let (status, _) = send(&app, "GET", &format!("/api/tools/{id}"), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn an_empty_name_is_refused() {
        let app = app();
        let (status, json) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "   " })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(json["error"].as_str().unwrap().contains("name"));
    }

    #[tokio::test]
    async fn a_profile_is_stored_and_its_depths_follow_the_core_rule() {
        let app = app();
        let (_, created) = send(
            &app,
            "POST",
            "/api/tools",
            Some(serde_json::json!({ "name": "driver" })),
        )
        .await;
        let id = created["id"].as_i64().unwrap();

        let (status, res) = send(
            &app,
            "POST",
            &format!("/api/tools/{id}/thickness-profile"),
            Some(serde_json::json!({
                "stations": [
                    { "u": 0.0, "thickness_mm": 33.0 },
                    { "u": 50.0, "thickness_mm": 13.0 }
                ],
                "step_mm": 2.0
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["t_max"], 33.0);
        // (33+33)/2 = 33 -> 34 at step 2; (33+13)/2 = 23 -> 24 at step 2.
        assert_eq!(res["depths"], serde_json::json!([34.0, 24.0]));
        assert_eq!(res["tool"]["stations"].as_array().unwrap().len(), 2);

        let (_, read) = send(&app, "GET", &format!("/api/tools/{id}"), None).await;
        assert_eq!(read["stations"].as_array().unwrap().len(), 2);
    }

    fn ui_fixture() -> (PathBuf, tempfile::TempDir) {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("index.html"),
            "<!doctype html><title>sporvaerk</title>",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("assets")).unwrap();
        std::fs::write(dir.path().join("assets/app.js"), "console.log('ui')").unwrap();
        (dir.path().to_path_buf(), dir)
    }

    #[tokio::test]
    async fn the_ui_is_served_with_an_spa_fallback_and_the_api_stays_json() {
        let (dir, _keep) = ui_fixture();
        let store = Store::open_in_memory().unwrap();
        let app = router_with_ui(AppState::new(store), dir);

        // a real asset
        let res = app
            .clone()
            .oneshot(Request::get("/assets/app.js").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert!(
            res.headers()
                .get("content-type")
                .unwrap()
                .to_str()
                .unwrap()
                .contains("javascript")
        );

        // a navigation falls back to index.html
        let res = app
            .clone()
            .oneshot(Request::get("/tools/1").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(
            String::from_utf8(body.to_vec())
                .unwrap()
                .contains("<title>sporvaerk</title>")
        );

        // an unknown API path stays a JSON 404, not HTML
        let res = app
            .clone()
            .oneshot(Request::get("/api/nope").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        assert!(
            res.headers()
                .get("content-type")
                .unwrap()
                .to_str()
                .unwrap()
                .contains("json")
        );

        // traversal is refused
        let res = app
            .clone()
            .oneshot(Request::get("/../etc/passwd").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert!(res.status() == StatusCode::BAD_REQUEST || res.status() == StatusCode::NOT_FOUND);

        // health still works beside the UI
        let res = app
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn a_profile_on_a_missing_tool_is_not_found() {
        let app = app();
        let (status, _) = send(
            &app,
            "POST",
            "/api/tools/99/thickness-profile",
            Some(serde_json::json!({ "stations": [] })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_generated_bin_is_an_stl_with_its_volume_and_watertightness_reported() {
        let app = app();
        let body = serde_json::json!({
            "grid_x": 2.0, "grid_y": 1.0, "height_units": 4.0,
            "magnets": false, "stacking_lip": false,
            "pockets": [{
                "points": [
                    {"x": 22.0, "y": 11.0}, {"x": 62.0, "y": 11.0},
                    {"x": 62.0, "y": 31.0}, {"x": 22.0, "y": 31.0}
                ]
            }]
        });
        let res = app
            .clone()
            .oneshot(
                Request::post("/api/bins/generate")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get("content-type").unwrap().to_str().unwrap(),
            "model/stl"
        );
        assert_eq!(
            res.headers()
                .get("x-sporvaerk-watertight")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );
        let volume: f64 = res
            .headers()
            .get("x-sporvaerk-volume-mm3")
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        // the legacy generator's volume for this bin and pocket (40 x 20 mm, 20 mm deep)
        assert!((volume - 77826.2938).abs() < 0.05, "volume {volume}");
        let tri_header = res
            .headers()
            .get("x-sporvaerk-triangles")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.len() > 84);
        let tri_count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]);
        assert_eq!(tri_count.to_string(), tri_header);
        assert_eq!(bytes.len(), 84 + tri_count as usize * 50);
    }

    #[tokio::test]
    async fn a_bin_with_a_non_positive_grid_is_refused() {
        let app = app();
        let body = serde_json::json!({"grid_x": 0.0, "grid_y": 1.0, "height_units": 4.0});
        let res = app
            .oneshot(
                Request::post("/api/bins/generate")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }
}
