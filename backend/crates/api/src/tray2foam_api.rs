//! The HTTP surface for tray2foam: an outline2tray manifest + pocket SVGs become a foam sheet.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use std::collections::HashMap;

use crate::tray2foam::{
    FoamError, read_tray_manifest, sheet_from_tray, tray_foam_dxf, tray_foam_manifest,
    tray_foam_svg,
};
use crate::{ApiError, AppState};

#[derive(Deserialize)]
pub struct Tray2FoamBody {
    /// The tray manifest (the JSON an outline2tray run writes).
    pub tray_manifest: serde_json::Value,
    /// The pocket SVGs keyed by the `svg` name the manifest names (e.g. "pocket-0.svg").
    #[serde(default)]
    pub pocket_svgs: HashMap<String, String>,
    #[serde(default = "default_foam")]
    pub foam_mm: f64,
}

fn default_foam() -> f64 {
    30.0
}

fn build(body: &Tray2FoamBody) -> Result<(crate::foam::Sheet, serde_json::Value), ApiError> {
    let tray =
        read_tray_manifest(&body.tray_manifest).map_err(|FoamError(e)| ApiError::Conflict(e))?;
    sheet_from_tray(&tray, &body.pocket_svgs, body.foam_mm)
        .map_err(|FoamError(e)| ApiError::Conflict(e))
}

/// `POST /api/tray2foam/sheet` — the foam sheet manifest (tray + cut records merged in).
pub async fn sheet_manifest(
    Json(body): Json<Tray2FoamBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (sheet, meta) = build(&body)?;
    Ok(Json(tray_foam_manifest(&sheet, &meta)))
}

/// `POST /api/tray2foam/sheet.dxf` — the cut file.
pub async fn sheet_dxf(Json(body): Json<Tray2FoamBody>) -> Result<Response, ApiError> {
    let (sheet, _) = build(&body)?;
    Ok((
        StatusCode::OK,
        [
            ("content-type", "application/dxf".to_string()),
            (
                "content-disposition",
                "attachment; filename=\"sheet.dxf\"".to_string(),
            ),
        ],
        tray_foam_dxf(&sheet),
    )
        .into_response())
}

/// `POST /api/tray2foam/sheet.svg` — the printable page.
pub async fn sheet_svg(Json(body): Json<Tray2FoamBody>) -> Result<Response, ApiError> {
    let (sheet, _) = build(&body)?;
    Ok((
        StatusCode::OK,
        [
            ("content-type", "image/svg+xml".to_string()),
            (
                "content-disposition",
                "attachment; filename=\"sheet.svg\"".to_string(),
            ),
        ],
        tray_foam_svg(&sheet),
    )
        .into_response())
}

/// Keep the State extractor unused warning away: the tray2foam routes need no store.
#[allow(dead_code)]
fn _state_is_unused(_: State<AppState>) {}
