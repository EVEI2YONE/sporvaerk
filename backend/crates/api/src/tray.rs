//! The Gridfinity tray generator: traced tool outlines become a printable Gridfinity bin with
//! each buffered outline cut into its top face, plus a per-pocket SVG and a manifest.
//!
//! Port of the legacy `outline2tray` (main:src/outline2tray/tray.py) onto this tree's own
//! kernel: the shelf packer and clearance offset are `foam::plan` / `bridge::offset_rings`, the
//! bin solid is `geom::build_bin`, and no external CAD binary is involved. The legacy script
//! drove SolidCraft through the pinned Gridfinity plugin; here the bin is built by our own
//! builder, so the output is `bin.stl` + `pocket-<i>.svg` + `manifest.json` (no `.step`/`.sc`
//! — this tree has no STEP writer and no SolidCraft design format).

use crate::foam::{Sheet, SheetPocket, SheetTool, plan};
use sporvaerk_core::Point;
use sporvaerk_geom::spec::{BinSpec, Pocket};

/// Gridfinity cell, mm.
pub const GRID_CELL: f64 = 42.0;
/// The plugin's outer size is 42·n − 0.5 mm (the 0.5 mm footprint clearance).
pub const GRID_GAP: f64 = 0.5;
/// Gridfinity height unit, mm.
pub const HEIGHT_UNIT: f64 = 7.0;
/// The plugin's height range: 2..20 units.
pub const MAX_UNITS: i64 = 20;
/// The largest bin searched automatically, per side.
pub const MAX_CELLS: i32 = 6;
/// The plugin's own clearance (a bin at (x, y) spans [x+0.25, x+0.25+w]).
pub const PLUGIN_CLEARANCE: f64 = 0.25;

#[derive(Clone, Debug)]
pub struct TrayError(pub String);

impl std::fmt::Display for TrayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The chosen bin and the pockets placed inside it (panel coordinates, mm).
#[derive(Clone, Debug)]
pub struct Fit {
    pub cells: (i32, i32),
    pub units: i64,
    pub sheet: Sheet,
}

impl Fit {
    /// The bin's outer footprint, mm (42·n − 0.5 per side).
    pub fn outer_mm(&self) -> (f64, f64) {
        (
            GRID_CELL * f64::from(self.cells.0) - GRID_GAP,
            GRID_CELL * f64::from(self.cells.1) - GRID_GAP,
        )
    }
    /// The bin's wall-top height, mm (units × 7).
    pub fn height_mm(&self) -> f64 {
        self.units as f64 * HEIGHT_UNIT
    }
}

/// Height units that hold the pocket depth plus the floor under it (plugin range 2..20).
pub fn height_units(tool_depth: f64, min_floor: f64) -> Result<i64, TrayError> {
    if tool_depth <= 0.0 {
        return Err(TrayError(format!(
            "--tool-depth must be positive, got {tool_depth} mm"
        )));
    }
    if min_floor < 0.0 {
        return Err(TrayError(format!(
            "--min-floor must not be negative, got {min_floor} mm"
        )));
    }
    let units = (2_i64).max(((tool_depth + min_floor) / HEIGHT_UNIT).ceil() as i64);
    if units > MAX_UNITS {
        return Err(TrayError(format!(
            "tool depth {tool_depth} mm + floor {min_floor} mm needs {units} height units, more than the plugin's {MAX_UNITS}"
        )));
    }
    Ok(units)
}

fn candidates(cells: Option<(i32, i32)>) -> Vec<(i32, i32)> {
    match cells {
        Some(c) => vec![c],
        None => {
            let mut v: Vec<(i32, i32)> = Vec::new();
            for w in 1..=MAX_CELLS {
                for d in 1..=MAX_CELLS {
                    v.push((w, d));
                }
            }
            v.sort_by_key(|c| (c.0 * c.1, c.0.max(c.1), c.0));
            v
        }
    }
}

/// The smallest bin (by area) whose interior holds every buffered outline.
pub fn choose_bin(
    tools: &[SheetTool],
    clearance: f64,
    web: f64,
    margin: f64,
    tool_depth: f64,
    min_floor: f64,
    cells: Option<(i32, i32)>,
) -> Result<Fit, TrayError> {
    if margin < 0.0 {
        return Err(TrayError(format!(
            "--margin must not be negative, got {margin} mm"
        )));
    }
    if clearance < 0.0 || web < 0.0 {
        return Err(TrayError(
            "--clearance and --web must not be negative".into(),
        ));
    }
    if tools.is_empty() {
        return Err(TrayError("at least one tool is needed".into()));
    }
    let units = height_units(tool_depth, min_floor)?;
    let candidates = candidates(cells);
    if let Some(c) = cells
        && (c.0.max(c.1) > MAX_CELLS || c.0 < 1 || c.1 < 1)
    {
        return Err(TrayError(format!(
            "bin {}x{} cells is outside the {} cell search limit",
            c.0, c.1, MAX_CELLS
        )));
    }
    let mut last: Option<String> = None;
    for (w, d) in candidates {
        let iw = GRID_CELL * f64::from(w) - GRID_GAP - 2.0 * margin;
        let ih = GRID_CELL * f64::from(d) - GRID_GAP - 2.0 * margin;
        if iw <= 0.0 || ih <= 0.0 {
            last = Some(format!(
                "bin {w}x{d} leaves no interior inside a {margin} mm margin"
            ));
            continue;
        }
        match plan(iw, ih, 0.0, clearance, web, tools) {
            Ok(sheet) => {
                return Ok(Fit {
                    cells: (w, d),
                    units,
                    sheet,
                });
            }
            Err(e) => last = Some(e.0),
        }
    }
    Err(TrayError(format!(
        "no bin up to {MAX_CELLS}x{MAX_CELLS} cells holds the outlines ({})",
        last.unwrap_or_else(|| "no candidate fits".into())
    )))
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

/// One placed pocket as an SVG in mm, centred on its bounding-box centre (y negated: SVG y is
/// down, the CAD import flips back). The viewBox is padded 1 mm so nothing touches its edge.
pub fn pocket_svg(p: &SheetPocket) -> String {
    const PAD: f64 = 1.0;
    let cx = p.x + p.width / 2.0;
    let cy = p.y + p.height / 2.0;
    let w = p.width + 2.0 * PAD;
    let h = p.height + 2.0 * PAD;
    let pts = |ring: &[(f64, f64)]| -> String {
        ring.iter()
            .map(|(x, y)| format!("{:.4},{:.4}", x - cx, -(y - cy)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut lines = Vec::new();
    lines.push("<?xml version=\"1.0\" encoding=\"UTF-8\"?>".to_string());
    lines.push(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.4}mm\" height=\"{:.4}mm\" viewBox=\"{:.4} {:.4} {:.4} {:.4}\">",
        w, h, -w / 2.0, -h / 2.0, w, h
    ));
    lines.push(format!(
        "  <polygon points=\"{}\" fill=\"black\" stroke=\"none\"/>",
        pts(&p.points)
    ));
    for ring in &p.holes {
        lines.push(format!(
            "  <polygon points=\"{}\" fill=\"white\" stroke=\"none\"/>",
            pts(ring)
        ));
    }
    lines.push("</svg>".to_string());
    let mut s = lines.join("\n");
    s.push('\n');
    s
}

/// The pocket's bbox centre in bin coordinates (the bin is centred on the origin).
pub fn pocket_centre(fit: &Fit, p: &SheetPocket) -> (f64, f64) {
    (
        p.x + p.width / 2.0 - fit.sheet.drawer_w / 2.0,
        p.y + p.height / 2.0 - fit.sheet.drawer_h / 2.0,
    )
}

/// The bin spec the tray is built with: the solved grid and units, a solid interior
/// (stacking lip on, no magnets), pockets cut to `tool_depth`.
pub fn tray_spec(fit: &Fit, tool_depth: f64) -> BinSpec {
    BinSpec {
        grid_x: f64::from(fit.cells.0),
        grid_y: f64::from(fit.cells.1),
        height_units: fit.units as f64,
        magnets: false,
        stacking_lip: true,
        cutout_depth: tool_depth,
        channels: Vec::new(),
        ..BinSpec::default()
    }
}

/// The placed pockets in the bin's layout frame, with the tool depth override applied.
pub fn tray_pockets(fit: &Fit, tool_depth: f64) -> Vec<Pocket> {
    fit.sheet
        .pockets
        .iter()
        .map(|p| Pocket {
            points: p
                .points
                .iter()
                .map(|(x, y)| Point { x: *x, y: *y })
                .collect(),
            holes: p
                .holes
                .iter()
                .map(|ring| ring.iter().map(|(x, y)| Point { x: *x, y: *y }).collect())
                .collect(),
            depth_override: Some(tool_depth),
            profile: None,
            finger_holes: Vec::new(),
        })
        .collect()
}

/// The manifest: the bin, the parameters and every pocket.
pub fn manifest(
    fit: &Fit,
    tool_depth: f64,
    clearance: f64,
    web: f64,
    margin: f64,
) -> serde_json::Value {
    use serde_json::json;
    let (outer_w, outer_d) = fit.outer_mm();
    let pockets: Vec<serde_json::Value> = fit
        .sheet
        .pockets
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let (cx, cy) = pocket_centre(fit, p);
            json!({
                "index": i,
                "source": p.source,
                "svg": format!("pocket-{i}.svg"),
                "rotation_deg": p.rotation,
                "center_mm": [round4(cx), round4(cy)],
                "bbox_mm": [round4(p.x), round4(p.y), round4(p.x + p.width), round4(p.y + p.height)],
                "width_mm": round4(p.width),
                "height_mm": round4(p.height),
                "area_mm2": round4(p.area),
                "hole_count": p.holes.len(),
            })
        })
        .collect();
    json!({
        "bin": {
            "cells": [fit.cells.0, fit.cells.1],
            "height_units": fit.units,
            "outer_mm": [round4(outer_w), round4(outer_d)],
            "height_mm": round4(fit.height_mm()),
            "inside": "Solid (for custom cutouts)",
            "stacking_lip": true,
        },
        "interior_mm": {
            "width": round4(fit.sheet.drawer_w),
            "height": round4(fit.sheet.drawer_h),
        },
        "params": {
            "tool_depth_mm": tool_depth,
            "clearance_mm": clearance,
            "web_mm": web,
            "margin_mm": margin,
        },
        "pockets": pockets,
        "outputs": { "stl": "bin.stl" },
    })
}
