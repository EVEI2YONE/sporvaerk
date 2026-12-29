//! Parity tests for the Gridfinity tray generator (the legacy outline2tray scenarios).

#![cfg(test)]

use crate::foam::SheetTool;
use crate::tray::*;
use sporvaerk_core::Point;

fn rect(w: f64, h: f64) -> Vec<Point> {
    // the legacy rect_svg fixture: a w x h rectangle centred on the origin with a 5 mm notch
    let (x0, y0) = (-w / 2.0, -h / 2.0);
    let n = 5.0;
    vec![
        Point { x: x0, y: y0 },
        Point { x: x0 + w, y: y0 },
        Point {
            x: x0 + w,
            y: y0 + h,
        },
        Point {
            x: x0 + w / 2.0 + n,
            y: y0 + h,
        },
        Point {
            x: x0 + w / 2.0,
            y: y0 + h - n,
        },
        Point {
            x: x0 + w / 2.0 - n,
            y: y0 + h,
        },
        Point { x: x0, y: y0 + h },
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

#[test]
fn smallest_bin_is_chosen_and_rotated_to_fit() {
    // 100.8 x 40.8 buffered -> 2 x 3 cells with the outline turned 90 degrees
    let fit = choose_bin(
        &[tool("pliers", 100.0, 40.0)],
        0.4,
        5.0,
        2.6,
        12.0,
        3.0,
        None,
    )
    .unwrap();
    assert_eq!(fit.cells, (2, 3));
    let rots: Vec<i32> = fit.sheet.pockets.iter().map(|p| p.rotation).collect();
    assert_eq!(rots, vec![90]);
    let (ow, od) = fit.outer_mm();
    assert!((ow - (GRID_CELL * 2.0 - GRID_GAP)).abs() < 1e-9);
    assert!((od - (GRID_CELL * 3.0 - GRID_GAP)).abs() < 1e-9);
}

#[test]
fn two_tools_share_one_bin() {
    let fit = choose_bin(
        &[tool("a", 60.0, 30.0), tool("b", 60.0, 30.0)],
        0.4,
        5.0,
        2.6,
        12.0,
        3.0,
        None,
    )
    .unwrap();
    assert_eq!(fit.sheet.pockets.len(), 2);
    assert!(fit.cells.0 * fit.cells.1 <= 12);
}

#[test]
fn height_units_cover_depth_plus_floor() {
    assert_eq!(height_units(12.0, 3.0).unwrap(), 3);
    assert_eq!(height_units(20.0, 3.0).unwrap(), 4);
    assert_eq!(height_units(4.0, 3.0).unwrap(), 2);
    assert!(height_units(140.0, 3.0).is_err());
    assert!(height_units(0.0, 3.0).is_err());
}

#[test]
fn a_tool_too_large_for_a_forced_bin_is_refused() {
    let err = choose_bin(
        &[tool("big", 200.0, 80.0)],
        0.4,
        5.0,
        2.6,
        12.0,
        3.0,
        Some((1, 1)),
    );
    assert!(err.is_err());
    let msg = err.unwrap_err().to_string();
    assert!(
        msg.contains("1x1") || msg.contains("cannot") || msg.contains("larger than"),
        "{msg}"
    );
}

#[test]
fn pocket_svg_viewbox_encloses_the_geometry() {
    let fit = choose_bin(
        &[tool("pliers", 60.0, 20.0)],
        0.4,
        5.0,
        2.6,
        12.0,
        3.0,
        Some((3, 1)),
    )
    .unwrap();
    let svg = pocket_svg(&fit.sheet.pockets[0]);
    assert!(svg.contains("width=\"") && svg.contains("mm\" height=\""));
    // the outer polygon only (no holes)
    assert_eq!(svg.matches("<polygon").count(), 1);
    // padded viewBox: parse the points and verify they sit strictly inside
    let vb: Vec<f64> = svg
        .split("viewBox=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .split_whitespace()
        .map(|v| v.parse::<f64>().unwrap())
        .collect();
    let pts = svg
        .split("points=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let xs: Vec<f64> = pts
        .split_whitespace()
        .map(|t| t.split(',').next().unwrap().parse::<f64>().unwrap())
        .collect();
    let ys: Vec<f64> = pts
        .split_whitespace()
        .map(|t| t.split(',').nth(1).unwrap().parse::<f64>().unwrap())
        .collect();
    let minx = xs.iter().cloned().fold(f64::INFINITY, f64::min);
    let maxx = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let miny = ys.iter().cloned().fold(f64::INFINITY, f64::min);
    let maxy = ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    assert!(vb[0] < minx && maxx < vb[0] + vb[2], "x in viewBox");
    assert!(vb[1] < miny && maxy < vb[1] + vb[3], "y in viewBox");
}

#[test]
fn interior_ring_becomes_a_white_polygon() {
    let mut t = tool("wrench", 80.0, 30.0);
    t.holes = vec![rect(16.0, 10.0)];
    let fit = choose_bin(&[t], 0.4, 5.0, 2.6, 12.0, 3.0, None).unwrap();
    let p = &fit.sheet.pockets[0];
    assert_eq!(p.holes.len(), 1);
    let svg = pocket_svg(p);
    assert_eq!(svg.matches("<polygon").count(), 2);
    assert!(svg.contains("fill=\"black\""));
    assert!(svg.contains("fill=\"white\""));
}

#[test]
fn manifest_records_the_bin_params_and_pockets() {
    let fit = choose_bin(
        &[tool("a", 60.0, 30.0), tool("b", 40.0, 20.0)],
        0.4,
        5.0,
        2.6,
        12.0,
        3.0,
        None,
    )
    .unwrap();
    let m = manifest(&fit, 12.0, 0.4, 5.0, 2.6);
    assert_eq!(
        m["bin"]["cells"],
        serde_json::json!([fit.cells.0, fit.cells.1])
    );
    assert_eq!(m["bin"]["height_units"], 3);
    assert_eq!(m["bin"]["inside"], "Solid (for custom cutouts)");
    assert_eq!(m["params"]["tool_depth_mm"], 12.0);
    assert_eq!(m["pockets"].as_array().unwrap().len(), 2);
    assert!(
        m["pockets"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["area_mm2"].as_f64().unwrap() > 0.0)
    );
}

#[test]
fn the_bin_stl_is_watertight_at_the_outer_size() {
    // a real STL build: 60x20 tool into a 3x1 tray, depth 12
    let fit = choose_bin(
        &[tool("pliers", 60.0, 20.0)],
        0.4,
        5.0,
        2.6,
        12.0,
        3.0,
        Some((3, 1)),
    )
    .unwrap();
    let spec = tray_spec(&fit, 12.0);
    let pockets = tray_pockets(&fit, 12.0);
    let bin = sporvaerk_geom::build_bin(&spec, &pockets).unwrap();
    let (stl, watertight) = bin.export().unwrap();
    assert!(watertight, "the tray bin is watertight");
    assert!(!stl.is_empty());
    // the outer footprint: 42*3-0.5 x 42*1-0.5, height 3*7 = 21 mm plus the stacking lip
    let (ow, od) = fit.outer_mm();
    assert!((ow - 125.5).abs() < 1e-6, "{ow}");
    assert!((od - 41.5).abs() < 1e-6, "{od}");
    assert!(bin.volume() > 0.0);
    assert!(bin.num_tri() > 0);
}

#[test]
fn a_plan_with_no_tools_is_refused() {
    let err = choose_bin(&[], 0.4, 5.0, 2.6, 12.0, 3.0, None);
    assert!(err.is_err());
    assert!(err.unwrap_err().to_string().contains("at least one tool"));
}
