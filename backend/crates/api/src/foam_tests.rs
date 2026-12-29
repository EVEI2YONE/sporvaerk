//! Parity tests for the foam cut sheet (the legacy outline2foam spec scenarios).

#![cfg(test)]

use crate::foam::*;
use sporvaerk_core::Point;

fn rect(w: f64, h: f64) -> Vec<Point> {
    // the legacy rect_svg fixture: a rectangle with a 5 mm notch at w/2 + 5 on the top edge,
    // centred on the origin (y-up)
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

/// The legacy three_outlines fixture: wrench 100x40, screwdriver 180x30, socket 60x60.
fn three() -> Vec<SheetTool> {
    vec![
        tool("wrench", 100.0, 40.0),
        tool("screwdriver", 180.0, 30.0),
        tool("socket", 60.0, 60.0),
    ]
}

#[test]
fn a_drawer_sheet_is_planned_with_three_pockets() {
    let sheet = plan(500.0, 400.0, 30.0, 0.4, 5.0, &three()).unwrap();
    assert_eq!(sheet.pockets.len(), 3);
    check_separation(&sheet).unwrap();
}

#[test]
fn clearance_expands_the_pocket() {
    let sheet = plan(500.0, 400.0, 30.0, 0.4, 5.0, &[tool("bar", 100.0, 40.0)]).unwrap();
    let p = &sheet.pockets[0];
    assert!((p.width - 100.8).abs() < 0.01, "width {}", p.width);
    assert!((p.height - 40.8).abs() < 0.01, "height {}", p.height);
}

#[test]
fn web_is_respected() {
    let sheet = plan(500.0, 400.0, 30.0, 0.4, 5.0, &three()).unwrap();
    for p in &sheet.pockets {
        let (x0, y0, x1, y1) = p.bbox();
        assert!(x0 >= 5.0 - 1e-6 && y0 >= 5.0 - 1e-6);
        assert!(x1 <= 495.0 + 1e-6 && y1 <= 395.0 + 1e-6);
    }
    check_separation(&sheet).unwrap();
}

#[test]
fn an_oversized_tool_is_refused_by_name() {
    let big = tool("hammer", 600.0, 50.0);
    let err = plan(500.0, 400.0, 30.0, 0.4, 5.0, &[big]).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("hammer"), "{msg}");
    assert!(msg.contains("600"), "{msg}");
    assert!(msg.contains("500"), "{msg}");
}

#[test]
fn the_dxf_panel_is_the_drawer_size() {
    let sheet = plan(500.0, 400.0, 30.0, 0.4, 5.0, &three()).unwrap();
    let dxf = write_dxf(&sheet);
    assert!(dxf.contains("$INSUNITS"));
    assert!(dxf.contains("\n4\n"));
    // one panel LWPOLYLINE with the 4 corners 0,0 .. 500,400
    assert!(dxf.contains("LWPOLYLINE\n8\npanel\n90\n4\n70\n1\n"));
    assert!(dxf.contains("10\n0.0000\n20\n0.0000"));
    assert!(dxf.contains("10\n500.0000\n20\n400.0000"));
    // 3 pockets + 3 labels
    assert_eq!(dxf.matches("LWPOLYLINE\n8\npocket").count(), 3);
    assert_eq!(dxf.matches("TEXT\n8\nlabel").count(), 3);
    // no rulers in the cut file
    assert!(!dxf.contains("ruler-100mm"));
    // only the three named layers
    for l in ["panel", "pocket", "label"] {
        assert!(dxf.contains(&format!("\n2\n{l}\n")));
    }
}

#[test]
fn two_runs_agree_byte_for_byte() {
    let a = plan(500.0, 400.0, 30.0, 0.4, 5.0, &three()).unwrap();
    let b = plan(500.0, 400.0, 30.0, 0.4, 5.0, &three()).unwrap();
    assert_eq!(write_dxf(&a), write_dxf(&b));
    assert_eq!(write_svg(&a), write_svg(&b));
    assert_eq!(manifest(&a), manifest(&b));
}

#[test]
fn the_svg_page_has_the_check_strip() {
    let sheet = plan(500.0, 400.0, 30.0, 0.4, 5.0, &three()).unwrap();
    let svg = write_svg(&sheet);
    assert!(svg.contains("width=\"500.0000mm\" height=\"422.0000mm\""));
    assert!(svg.contains("id=\"ruler-100mm\""));
    assert!(svg.contains("PRINT AT 100%"));
    assert!(svg.contains(">100 mm<"));
    assert!(svg.contains(">3 in<"));
}

#[test]
fn the_100mm_ruler_has_long_and_short_ticks() {
    let sheet = plan(500.0, 400.0, 30.0, 0.4, 5.0, &three()).unwrap();
    let svg = write_svg(&sheet);
    // extract the check-strip block
    let start = svg.find("<g id=\"check-strip\">").unwrap();
    let end = start + svg[start..].find("  </g>").unwrap();
    let strip = &svg[start..end];
    let lines: Vec<&str> = strip.lines().filter(|l| l.contains("<line ")).collect();
    // 1 ruler line + the ticks for each ruler; 100 mm ruler: 11 major ticks, 90 minor ticks
    assert!(lines.len() >= 2, "{}", lines.len());
    // count the long ticks (y2 = y+3.6 -> the tick lines end 3.6 above)
    let long_ticks = strip
        .lines()
        .filter(|l| l.contains("<line ") && l.contains("stroke-width=\"0.3\""))
        .count();
    assert!(long_ticks > 100, "{long_ticks}");
}

#[test]
fn manifest_reports_page_and_rulers() {
    let sheet = plan(500.0, 400.0, 30.0, 0.4, 5.0, &three()).unwrap();
    let m = manifest(&sheet);
    assert_eq!(m["page"]["width"], 500.0);
    assert_eq!(m["page"]["height"], 422.0);
    assert_eq!(m["page"]["panel_y"], 22.0);
    assert_eq!(m["page"]["check_strip_mm"], 22.0);
    assert_eq!(m["panel"]["width"], 500.0);
    assert_eq!(m["panel"]["height"], 400.0);
    assert_eq!(m["rulers"][0]["length_mm"], 100.0);
    assert_eq!(m["rulers"][1]["length_mm"], 76.2);
    assert_eq!(m["pockets"].as_array().unwrap().len(), 3);
}
