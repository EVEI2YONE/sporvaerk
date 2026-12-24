//! The HTTP surface: axum routes over the store, the rules from the core.
//!
//! The router is a value, so tests drive it without a socket (`oneshot`), and the binary in
//! `main.rs` only parses flags and binds it.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sporvaerk_core::station_depth;
use sporvaerk_store::{Station, Store, StoreError};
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

/// The router: `/health` plus the tools resource.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/tools", get(list_tools).post(create_tool))
        .route("/api/tools/{id}", get(get_tool).delete(delete_tool))
        .route("/api/tools/{id}/thickness-profile", post(set_profile))
        .with_state(state)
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
}
