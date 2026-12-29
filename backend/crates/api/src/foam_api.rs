//! The HTTP surface for the foam cut sheet: a plan (JSON manifest) plus its DXF and SVG bodies.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::foam::{self, SheetTool, manifest, plan, write_dxf, write_svg};
use crate::{ApiError, AppState};

#[derive(Deserialize)]
pub struct SheetBody {
    pub drawer_w: f64,
    pub drawer_h: f64,
    #[serde(default = "default_foam")]
    pub foam_mm: f64,
    #[serde(default = "default_clearance")]
    pub clearance_mm: f64,
    #[serde(default = "default_web")]
    pub web_mm: f64,
    /// The tools to place; empty/absent means every tool in the library.
    #[serde(default)]
    pub tool_ids: Vec<i64>,
}

fn default_foam() -> f64 {
    30.0
}
fn default_clearance() -> f64 {
    0.4
}
fn default_web() -> f64 {
    5.0
}

fn collect_tools(state: &AppState, ids: &[i64]) -> Result<Vec<SheetTool>, ApiError> {
    let store = state.lock_store()?;
    let tools = if ids.is_empty() {
        store.list_tools()?
    } else {
        let mut v = Vec::new();
        for id in ids {
            v.push(store.get_tool(*id)?);
        }
        v
    };
    let out: Vec<SheetTool> = tools
        .into_iter()
        .filter(|t| t.outline.len() >= 3)
        .map(|t| SheetTool {
            source: format!("{}.svg", t.name.replace(' ', "-")),
            outer: t.outline.clone(),
            holes: vec![],
            smoothed: t.smoothed,
            smooth_level: t.smooth_level,
        })
        .collect();
    if out.is_empty() {
        return Err(ApiError::Conflict(
            "no traced tools to put on a foam sheet".into(),
        ));
    }
    Ok(out)
}

fn build_sheet(state: &AppState, body: &SheetBody) -> Result<foam::Sheet, ApiError> {
    if body.drawer_w <= 0.0 || body.drawer_h <= 0.0 {
        return Err(ApiError::Conflict(format!(
            "drawer must have positive dimensions, got {}x{}",
            body.drawer_w, body.drawer_h
        )));
    }
    if body.foam_mm <= 0.0 {
        return Err(ApiError::Conflict(format!(
            "foam thickness must be positive, got {}",
            body.foam_mm
        )));
    }
    if body.clearance_mm < 0.0 || body.web_mm < 0.0 {
        return Err(ApiError::Conflict(
            "clearance and web must not be negative".into(),
        ));
    }
    let tools = collect_tools(state, &body.tool_ids)?;
    plan(
        body.drawer_w,
        body.drawer_h,
        body.foam_mm,
        body.clearance_mm,
        body.web_mm,
        &tools,
    )
    .map_err(|e| ApiError::Conflict(e.0))
}

/// `POST /api/foam/sheet` — the manifest JSON.
pub async fn sheet_manifest(
    State(state): State<AppState>,
    Json(body): Json<SheetBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let s = build_sheet(&state, &body)?;
    Ok(Json(manifest(&s)))
}

/// `POST /api/foam/sheet.dxf` — the cut file as an attachment.
pub async fn sheet_dxf(
    State(state): State<AppState>,
    Json(body): Json<SheetBody>,
) -> Result<Response, ApiError> {
    let s = build_sheet(&state, &body)?;
    Ok((
        StatusCode::OK,
        [
            ("content-type", "application/dxf".to_string()),
            (
                "content-disposition",
                "attachment; filename=\"sheet.dxf\"".to_string(),
            ),
        ],
        write_dxf(&s),
    )
        .into_response())
}

/// `POST /api/foam/sheet.svg` — the printable page as an attachment.
pub async fn sheet_svg(
    State(state): State<AppState>,
    Json(body): Json<SheetBody>,
) -> Result<Response, ApiError> {
    let s = build_sheet(&state, &body)?;
    Ok((
        StatusCode::OK,
        [
            ("content-type", "image/svg+xml".to_string()),
            (
                "content-disposition",
                "attachment; filename=\"sheet.svg\"".to_string(),
            ),
        ],
        write_svg(&s),
    )
        .into_response())
}
