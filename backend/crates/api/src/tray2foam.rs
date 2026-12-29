//! tray2foam: rebuild an outline2tray output directory as a 1:1 shadow-foam cut sheet.
//!
//! Port of the legacy `tray2foam` (main:src/tray2foam/foam.py). Input is the tray manifest
//! (bin outer size, params, pockets with bbox/area/svg) and the pocket SVGs; output is the
//! same sheet format as `foam` (panel = the bin's outer footprint, pockets at the tray's
//! positions shifted by the lip margin), plus the `cut` record (depth, foam, base).

use crate::foam::{
    CHECK_STRIP_MM, RULER_X0, RULERS, Sheet, SheetPocket, manifest as foam_manifest, write_dxf,
    write_svg,
};

/// The base the Shadow Foam guide says to leave under a pocket, mm.
pub const SHADOWFOAM_BASE_MM: f64 = 10.0;
/// The manifest bbox against the pocket SVG's own bounding box, mm.
pub const BBOX_TOLERANCE_MM: f64 = 0.05;

#[derive(Clone, Debug)]
pub struct FoamError(pub String);

impl std::fmt::Display for FoamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A pocket SVG's rings: the outer contour and the interior holes.
pub type PocketRings = (Vec<(f64, f64)>, Vec<Vec<(f64, f64)>>);

/// A parsed pocket SVG: the outer contour first, then its holes.
pub fn read_pocket_svg(text: &str, name: &str) -> Result<PocketRings, FoamError> {
    if text.contains("<!DOCTYPE") || text.contains("<!ENTITY") {
        return Err(FoamError(format!(
            "{name}: DOCTYPE/ENTITY declarations are refused"
        )));
    }
    if !text.contains("<svg") {
        return Err(FoamError(format!("{name}: not an SVG")));
    }
    let mut rings: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut rest = text;
    while let Some(pos) = rest.find("<polygon") {
        let after = &rest[pos..];
        let end = after
            .find('>')
            .ok_or_else(|| FoamError(format!("{name}: unterminated polygon")))?;
        let tag = &after[..end];
        let pts_attr = tag
            .split("points=\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("");
        let mut pts = Vec::new();
        for token in pts_attr.split_whitespace() {
            let mut parts = token.split(',');
            let x = parts
                .next()
                .and_then(|v| v.parse::<f64>().ok())
                .ok_or_else(|| FoamError(format!("{name}: bad point {token}")))?;
            let y = parts
                .next()
                .and_then(|v| v.parse::<f64>().ok())
                .ok_or_else(|| FoamError(format!("{name}: bad point {token}")))?;
            pts.push((x, y));
        }
        if pts.len() < 3 {
            return Err(FoamError(format!(
                "{name}: a polygon needs at least 3 points, got {}",
                pts.len()
            )));
        }
        rings.push(pts);
        rest = &after[end..];
    }
    if rings.is_empty() {
        return Err(FoamError(format!("{name}: no <polygon> found")));
    }
    let outer = rings.remove(0);
    Ok((outer, rings))
}

/// One pocket entry from a tray manifest.
#[derive(Clone, Debug)]
pub struct TrayPocketEntry {
    pub source: String,
    pub svg: String,
    pub rotation_deg: i32,
    pub bbox_mm: [f64; 4],
    pub area_mm2: f64,
}

/// The tray manifest fields tray2foam reads.
#[derive(Clone, Debug)]
pub struct TrayManifest {
    pub outer_w: f64,
    pub outer_h: f64,
    pub margin: f64,
    pub tool_depth: f64,
    pub clearance: f64,
    pub web: f64,
    pub pockets: Vec<TrayPocketEntry>,
}

/// Read the tray manifest JSON into the fields the sheet needs.
pub fn read_tray_manifest(json: &serde_json::Value) -> Result<TrayManifest, FoamError> {
    let bad = |what: &str| {
        FoamError(format!(
            "not an outline2tray manifest (missing or bad {what})"
        ))
    };
    let bin = json.get("bin").ok_or_else(|| bad("bin"))?;
    let outer = bin
        .get("outer_mm")
        .and_then(|v| v.as_array())
        .ok_or_else(|| bad("bin.outer_mm"))?;
    if outer.len() != 2 {
        return Err(bad("bin.outer_mm"));
    }
    let outer_w = outer[0].as_f64().ok_or_else(|| bad("bin.outer_mm"))?;
    let outer_h = outer[1].as_f64().ok_or_else(|| bad("bin.outer_mm"))?;
    let params = json.get("params").ok_or_else(|| bad("params"))?;
    let margin = params
        .get("margin_mm")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let tool_depth = params
        .get("tool_depth_mm")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| bad("params.tool_depth_mm"))?;
    let clearance = params
        .get("clearance_mm")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let web = params.get("web_mm").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let entries = json
        .get("pockets")
        .and_then(|v| v.as_array())
        .ok_or_else(|| bad("pockets"))?;
    if entries.is_empty() {
        return Err(FoamError("no pockets".into()));
    }
    let mut pockets = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let bbox = e
            .get("bbox_mm")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_f64()).collect::<Vec<_>>())
            .unwrap_or_default();
        if bbox.len() != 4 {
            return Err(FoamError(format!(
                "pocket {i} bbox_mm needs 4 numbers, got {bbox:?}"
            )));
        }
        let svg = e
            .get("svg")
            .and_then(|v| v.as_str())
            .ok_or_else(|| FoamError(format!("pocket {i} is missing svg")))?
            .to_string();
        let area = e
            .get("area_mm2")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| FoamError(format!("pocket {i} is missing area_mm2")))?;
        let source = e
            .get("source")
            .and_then(|v| v.as_str())
            .unwrap_or(&svg)
            .to_string();
        let rotation_deg = e.get("rotation_deg").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        pockets.push(TrayPocketEntry {
            source,
            svg,
            rotation_deg,
            bbox_mm: [bbox[0], bbox[1], bbox[2], bbox[3]],
            area_mm2: area,
        });
    }
    Ok(TrayManifest {
        outer_w,
        outer_h,
        margin,
        tool_depth,
        clearance,
        web,
        pockets,
    })
}

/// Build the foam sheet for a tray: the panel is the bin's outer footprint, the pockets are
/// the tray's polygons shifted by the lip margin.
pub fn sheet_from_tray(
    tray: &TrayManifest,
    pocket_svgs: &std::collections::HashMap<String, String>,
    foam: f64,
) -> Result<(Sheet, serde_json::Value), FoamError> {
    if foam <= 0.0 || !foam.is_finite() {
        return Err(FoamError(format!("--foam must be positive, got {foam} mm")));
    }
    if foam <= tray.tool_depth {
        return Err(FoamError(format!(
            "foam {foam} mm cannot hold a {} mm deep pocket and leave a base; use --foam above {} mm",
            tray.tool_depth, tray.tool_depth
        )));
    }
    let margin = tray.margin;
    let mut pockets: Vec<SheetPocket> = Vec::new();
    for (i, entry) in tray.pockets.iter().enumerate() {
        let text = pocket_svgs
            .get(&entry.svg)
            .ok_or_else(|| FoamError(format!("pocket {i}: missing {}", entry.svg)))?;
        let (outer, holes) = read_pocket_svg(text, &entry.svg)?;
        let cx = (entry.bbox_mm[0] + entry.bbox_mm[2]) / 2.0 + margin;
        let cy = (entry.bbox_mm[1] + entry.bbox_mm[3]) / 2.0 + margin;
        let to_panel = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> {
            pts.iter().map(|(x, y)| (cx + x, cy - y)).collect()
        };
        let points = to_panel(&outer);
        let xs: Vec<f64> = points.iter().map(|p| p.0).collect();
        let ys: Vec<f64> = points.iter().map(|p| p.1).collect();
        let x0 = xs.iter().cloned().fold(f64::INFINITY, f64::min);
        let y0 = ys.iter().cloned().fold(f64::INFINITY, f64::min);
        let x1 = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let y1 = ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let tol = BBOX_TOLERANCE_MM;
        if (x0 - (entry.bbox_mm[0] + margin)).abs() > tol
            || (y0 - (entry.bbox_mm[1] + margin)).abs() > tol
            || (x1 - (entry.bbox_mm[2] + margin)).abs() > tol
            || (y1 - (entry.bbox_mm[3] + margin)).abs() > tol
        {
            return Err(FoamError(format!(
                "pocket {i} bbox_mm does not match {}",
                entry.svg
            )));
        }
        pockets.push(SheetPocket {
            source: entry.source.clone(),
            rotation: entry.rotation_deg,
            x: x0,
            y: y0,
            width: x1 - x0,
            height: y1 - y0,
            area: entry.area_mm2,
            points,
            holes: holes.iter().map(|h| to_panel(h)).collect(),
        });
    }
    let sheet = Sheet {
        drawer_w: tray.outer_w,
        drawer_h: tray.outer_h,
        foam,
        clearance: tray.clearance,
        web: tray.web,
        pockets,
    };
    let meta = serde_json::json!({
        "tray": {
            "outer_mm": [tray.outer_w, tray.outer_h],
            "margin_mm": margin,
        },
        "cut": {
            "tool_depth_mm": tray.tool_depth,
            "foam_mm": foam,
            "base_mm": (foam - tray.tool_depth * 1.0_f64).max(0.0),
        },
        "source": "tray2foam",
    });
    Ok((sheet, meta))
}

/// The sheet manifest with the tray metadata merged in.
pub fn tray_foam_manifest(sheet: &Sheet, meta: &serde_json::Value) -> serde_json::Value {
    let mut m = foam_manifest(sheet);
    if let (Some(obj), Some(extra)) = (m.as_object_mut(), meta.as_object()) {
        for (k, v) in extra {
            obj.insert(k.clone(), v.clone());
        }
    }
    m
}

/// Round-trip helper: the sheet's DXF and SVG bodies.
pub fn tray_foam_dxf(sheet: &Sheet) -> String {
    write_dxf(sheet)
}
pub fn tray_foam_svg(sheet: &Sheet) -> String {
    write_svg(sheet)
}

/// The cut-strip constants tray2foam's sheet shares with the foam sheet.
pub fn page_height(drawer_h: f64) -> f64 {
    drawer_h + CHECK_STRIP_MM
}
pub fn ruler_x0() -> f64 {
    RULER_X0
}
pub fn rulers() -> &'static [crate::foam::Ruler] {
    &RULERS
}
