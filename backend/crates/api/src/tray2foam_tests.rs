//! Parity tests for tray2foam (the legacy tray2foam scenarios).

#![cfg(test)]

use crate::foam::SheetTool;
use crate::tray::{self, pocket_svg};
use crate::tray2foam::*;
use sporvaerk_core::Point;
use std::collections::HashMap;

fn rect(w: f64, h: f64) -> Vec<Point> {
    vec![
        Point {
            x: -w / 2.0,
            y: -h / 2.0,
        },
        Point {
            x: w / 2.0,
            y: -h / 2.0,
        },
        Point {
            x: w / 2.0,
            y: h / 2.0,
        },
        Point {
            x: -w / 2.0,
            y: h / 2.0,
        },
    ]
}

fn tool(name: &str, w: f64, h: f64) -> SheetTool {
    SheetTool {
        source: format!("{name}.svg"),
        outer: rect(w, h),
        holes: vec![],
        smoothed: false,
        smooth_level: 0.5,
    }
}

/// Build a real tray manifest + pocket SVGs (the M8 format, no CAD run).
fn make_tray(w: f64, h: f64, depth: f64) -> (serde_json::Value, HashMap<String, String>) {
    let fit = tray::choose_bin(&[tool("pliers", w, h)], 0.4, 5.0, 2.6, depth, 3.0, None).unwrap();
    let m = tray::manifest(&fit, depth, 0.4, 5.0, 2.6);
    let mut svgs = HashMap::new();
    for (i, p) in fit.sheet.pockets.iter().enumerate() {
        svgs.insert(format!("pocket-{i}.svg"), pocket_svg(p));
    }
    (m, svgs)
}

#[test]
fn sheet_panel_is_the_bin_footprint_and_pockets_are_shifted_by_the_margin() {
    let (m, svgs) = make_tray(100.0, 40.0, 12.0);
    let tray_m = read_tray_manifest(&m).unwrap();
    let (sheet, meta) = sheet_from_tray(&tray_m, &svgs, 30.0).unwrap();
    assert_eq!(sheet.drawer_w, tray_m.outer_w);
    assert_eq!(sheet.drawer_h, tray_m.outer_h);
    assert_eq!(sheet.foam, 30.0);
    assert_eq!(sheet.web, 5.0);
    assert_eq!(sheet.clearance, 0.4);
    assert_eq!(sheet.pockets.len(), 1);
    let p = &sheet.pockets[0];
    let tb: Vec<f64> = m["pockets"][0]["bbox_mm"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let margin = 2.6;
    assert!((p.x - (tb[0] + margin)).abs() < 1e-3);
    assert!((p.y - (tb[1] + margin)).abs() < 1e-3);
    assert!((p.width - (tb[2] - tb[0])).abs() < 1e-3);
    assert!((p.height - (tb[3] - tb[1])).abs() < 1e-3);
    assert_eq!(meta["cut"]["tool_depth_mm"], 12.0);
    assert_eq!(meta["cut"]["foam_mm"], 30.0);
    assert_eq!(meta["cut"]["base_mm"], 18.0);
}

#[test]
fn pocket_stays_inside_the_panel_with_the_web() {
    let (m, svgs) = make_tray(100.0, 40.0, 12.0);
    let tray_m = read_tray_manifest(&m).unwrap();
    let (sheet, _) = sheet_from_tray(&tray_m, &svgs, 30.0).unwrap();
    let p = &sheet.pockets[0];
    assert!(p.x >= 5.0 - 1e-6 && p.y >= 5.0 - 1e-6);
    assert!(p.x + p.width <= sheet.drawer_w - 5.0 + 1e-6);
    assert!(p.y + p.height <= sheet.drawer_h - 5.0 + 1e-6);
}

#[test]
fn foam_no_thicker_than_the_pocket_is_refused() {
    let (m, svgs) = make_tray(100.0, 40.0, 12.0);
    let tray_m = read_tray_manifest(&m).unwrap();
    let err = sheet_from_tray(&tray_m, &svgs, 12.0);
    assert!(err.is_err());
    let msg = err.unwrap_err().to_string();
    assert!(
        msg.contains("12") && msg.to_lowercase().contains("foam"),
        "{msg}"
    );
}

#[test]
fn a_thin_base_is_allowed_and_recorded() {
    let (m, svgs) = make_tray(100.0, 40.0, 12.0);
    let tray_m = read_tray_manifest(&m).unwrap();
    let (_, meta) = sheet_from_tray(&tray_m, &svgs, 15.0).unwrap();
    assert_eq!(meta["cut"]["base_mm"], 3.0);
}

#[test]
fn a_manifest_that_disagrees_with_its_pocket_svg_is_refused() {
    let (mut m, svgs) = make_tray(100.0, 40.0, 12.0);
    m["pockets"][0]["bbox_mm"] = serde_json::json!([0.0, 0.0, 10.0, 10.0]);
    let tray_m = read_tray_manifest(&m).unwrap();
    let err = sheet_from_tray(&tray_m, &svgs, 30.0);
    assert!(err.is_err());
    assert!(err.unwrap_err().to_string().contains("does not match"));
}

#[test]
fn a_manifest_without_pockets_is_refused() {
    let (mut m, _) = make_tray(100.0, 40.0, 12.0);
    m["pockets"] = serde_json::json!([]);
    let err = read_tray_manifest(&m);
    assert!(err.is_err());
    assert!(err.unwrap_err().to_string().contains("no pockets"));
}

#[test]
fn the_dxf_panel_is_the_bin_outer_size() {
    let (m, svgs) = make_tray(100.0, 40.0, 12.0);
    let tray_m = read_tray_manifest(&m).unwrap();
    let (sheet, _) = sheet_from_tray(&tray_m, &svgs, 30.0).unwrap();
    let dxf = tray_foam_dxf(&sheet);
    assert!(dxf.contains("$INSUNITS"));
    assert!(dxf.contains("LWPOLYLINE\n8\npanel\n"));
    // pocket polylines and a label
    assert_eq!(dxf.matches("LWPOLYLINE\n8\npocket").count(), 1);
    assert_eq!(dxf.matches("TEXT\n8\nlabel").count(), 1);
}

#[test]
fn the_svg_carries_the_check_strip() {
    let (m, svgs) = make_tray(100.0, 40.0, 12.0);
    let tray_m = read_tray_manifest(&m).unwrap();
    let (sheet, _) = sheet_from_tray(&tray_m, &svgs, 30.0).unwrap();
    let svg = tray_foam_svg(&sheet);
    assert!(svg.contains("PRINT AT 100%"));
    assert!(svg.contains("ruler-100mm"));
    assert!(svg.contains(&format!("height=\"{:.4}mm\"", page_height(sheet.drawer_h))));
}

#[test]
fn interior_ring_becomes_a_second_pocket_contour() {
    // a tool with an interior hole: the pocket SVG has two polygons, the DXF two pocket loops
    let mut t = tool("wrench", 80.0, 30.0);
    t.holes = vec![rect(16.0, 10.0)];
    let fit = tray::choose_bin(&[t], 0.4, 5.0, 2.6, 12.0, 3.0, None).unwrap();
    let m = tray::manifest(&fit, 12.0, 0.4, 5.0, 2.6);
    let mut svgs = HashMap::new();
    for (i, p) in fit.sheet.pockets.iter().enumerate() {
        svgs.insert(format!("pocket-{i}.svg"), pocket_svg(p));
    }
    assert_eq!(m["pockets"][0]["hole_count"], 1);
    let tray_m = read_tray_manifest(&m).unwrap();
    let (sheet, _) = sheet_from_tray(&tray_m, &svgs, 30.0).unwrap();
    assert_eq!(sheet.pockets[0].holes.len(), 1);
    let dxf = tray_foam_dxf(&sheet);
    assert_eq!(dxf.matches("LWPOLYLINE\n8\npocket").count(), 2);
}

#[test]
fn two_runs_agree() {
    let (m, svgs) = make_tray(100.0, 40.0, 12.0);
    let tray_m = read_tray_manifest(&m).unwrap();
    let (a, _) = sheet_from_tray(&tray_m, &svgs, 30.0).unwrap();
    let (b, _) = sheet_from_tray(&tray_m, &svgs, 30.0).unwrap();
    assert_eq!(tray_foam_dxf(&a), tray_foam_dxf(&b));
    assert_eq!(tray_foam_svg(&a), tray_foam_svg(&b));
}
