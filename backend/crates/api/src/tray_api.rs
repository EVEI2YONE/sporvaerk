//! The HTTP surface for the Gridfinity tray: a plan (manifest) plus its STL and pocket SVGs.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::foam::SheetTool;
use crate::tray::{self, Fit, TrayError};
use crate::{ApiError, AppState};

#[derive(Deserialize)]
pub struct TrayBody {
    /// Tool ids to place; empty = every traced tool.
    #[serde(default)]
    pub tool_ids: Vec<i64>,
    #[serde(default = "default_depth")]
    pub tool_depth_mm: f64,
    #[serde(default = "default_floor")]
    pub min_floor_mm: f64,
    #[serde(default = "default_clearance")]
    pub clearance_mm: f64,
    #[serde(default = "default_web")]
    pub web_mm: f64,
    #[serde(default = "default_margin")]
    pub margin_mm: f64,
    /// Force the bin size in cells (otherwise the smallest fitting bin is chosen).
    #[serde(default)]
    pub cells: Option<[i32; 2]>,
}

fn default_depth() -> f64 {
    12.0
}
fn default_floor() -> f64 {
    3.0
}
fn default_clearance() -> f64 {
    0.4
}
fn default_web() -> f64 {
    5.0
}
fn default_margin() -> f64 {
    2.6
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
            "no traced tools to put on a tray".into(),
        ));
    }
    Ok(out)
}

fn solve(state: &AppState, body: &TrayBody) -> Result<Fit, ApiError> {
    let tools = collect_tools(state, &body.tool_ids)?;
    let cells = body.cells.map(|c| (c[0], c[1]));
    tray::choose_bin(
        &tools,
        body.clearance_mm,
        body.web_mm,
        body.margin_mm,
        body.tool_depth_mm,
        body.min_floor_mm,
        cells,
    )
    .map_err(|TrayError(e)| ApiError::Conflict(e))
}

/// `POST /api/tray/manifest` — the tray manifest JSON.
pub async fn tray_manifest(
    State(state): State<AppState>,
    Json(body): Json<TrayBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let fit = solve(&state, &body)?;
    Ok(Json(tray::manifest(
        &fit,
        body.tool_depth_mm,
        body.clearance_mm,
        body.web_mm,
        body.margin_mm,
    )))
}

/// `POST /api/tray/stl` — the bin as a binary STL, with what was proven in the headers.
pub async fn tray_stl(
    State(state): State<AppState>,
    Json(body): Json<TrayBody>,
) -> Result<Response, ApiError> {
    let fit = solve(&state, &body)?;
    let spec = tray::tray_spec(&fit, body.tool_depth_mm);
    let pockets = tray::tray_pockets(&fit, body.tool_depth_mm);
    let bin = sporvaerk_geom::build_bin(&spec, &pockets)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let (stl, watertight) = bin
        .export()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let mut res = stl.into_response();
    let (ow, od) = fit.outer_mm();
    let headers = [
        ("content-type", "model/stl".to_string()),
        ("x-sporvaerk-volume-mm3", format!("{:.4}", bin.volume())),
        ("x-sporvaerk-triangles", bin.num_tri().to_string()),
        ("x-sporvaerk-watertight", watertight.to_string()),
        (
            "x-sporvaerk-cells",
            format!("{}x{}", fit.cells.0, fit.cells.1),
        ),
        ("x-sporvaerk-units", fit.units.to_string()),
        ("x-sporvaerk-outer-mm", format!("{ow:.4}x{od:.4}")),
        ("x-sporvaerk-pockets", fit.sheet.pockets.len().to_string()),
    ];
    for (k, v) in headers {
        if let Ok(name) = axum::http::HeaderName::from_bytes(k.as_bytes())
            && let Ok(value) = axum::http::HeaderValue::from_str(&v)
        {
            res.headers_mut().insert(name, value);
        }
    }
    Ok(res)
}

/// `POST /api/tray/pocket/{i}.svg` — one placed pocket SVG (the per-pocket record).
pub async fn tray_pocket_svg(
    State(state): State<AppState>,
    axum::extract::Path(i): axum::extract::Path<usize>,
    Json(body): Json<TrayBody>,
) -> Result<Response, ApiError> {
    let fit = solve(&state, &body)?;
    let pocket = fit
        .sheet
        .pockets
        .get(i)
        .ok_or_else(|| ApiError::NotFound(format!("no pocket {i}")))?;
    Ok((
        StatusCode::OK,
        [
            ("content-type", "image/svg+xml".to_string()),
            (
                "content-disposition",
                format!("attachment; filename=\"pocket-{i}.svg\""),
            ),
        ],
        tray::pocket_svg(pocket),
    )
        .into_response())
}
