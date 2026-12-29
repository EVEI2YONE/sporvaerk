//! The 1:1 drawer foam cut sheet: tool outlines shelf-packed into a measured drawer, written
//! as an SVG page (with a print-scale check strip) and a DXF cut file (panel, pockets, labels).
//!
//! Parity with the legacy Python `outline2foam` (main:src/outline2foam/sheet.py): the same
//! shelf rule (input order, quarter turns 0 then 90, web between pockets and to the edge),
//! the same 22 mm check strip, the same DXF layers and the same manifest fields.
//!
//! Coordinates here are y-up panel millimetres with the panel's bottom-left at (0, 0); the
//! SVG writer flips y about the page height.

use sporvaerk_core::Point;

/// The check strip below the panel: two rulers and the print instruction (mm).
pub const CHECK_STRIP_MM: f64 = 22.0;
/// Where the rulers start on the page, mm.
pub const RULER_X0: f64 = 5.0;
/// The print-scale instruction printed under both rulers.
pub const CHECK_INSTRUCTION: &str =
    "PRINT AT 100% (no fit-to-page). Measure both bars: 100 mm and 3 in (76.2 mm).";
const EPS: f64 = 1e-6;

/// A calibration bar: overall length in mm, tick spacings in mm, page y (y-up).
#[derive(Clone, Debug)]
pub struct Ruler {
    pub name: &'static str,
    pub length_mm: f64,
    pub minor_mm: f64,
    pub major_mm: f64,
    pub y_mm: f64,
    pub line_id: &'static str,
}

/// The two rulers drawn on the check strip.
pub const RULERS: [Ruler; 2] = [
    Ruler {
        name: "100 mm",
        length_mm: 100.0,
        minor_mm: 1.0,
        major_mm: 10.0,
        y_mm: 12.6,
        line_id: "ruler-100mm",
    },
    Ruler {
        name: "3 in",
        length_mm: 76.2,
        minor_mm: 6.35,
        major_mm: 25.4,
        y_mm: 4.4,
        line_id: "ruler-3in",
    },
];

/// One tool outline offered to the sheet: outer ring (mm, y-up, its own origin) and holes.
#[derive(Clone, Debug)]
pub struct SheetTool {
    pub source: String,
    pub outer: Vec<Point>,
    pub holes: Vec<Vec<Point>>,
    pub smoothed: bool,
    pub smooth_level: f64,
}

/// One placed pocket on the panel: exterior contour in panel coordinates (mm, y-up) plus holes.
#[derive(Clone, Debug)]
pub struct SheetPocket {
    pub source: String,
    pub rotation: i32,
    /// Bottom-left of the placed bounding box, mm from the panel's bottom-left.
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub area: f64,
    pub points: Vec<(f64, f64)>,
    pub holes: Vec<Vec<(f64, f64)>>,
}

impl SheetPocket {
    pub fn bbox(&self) -> (f64, f64, f64, f64) {
        (self.x, self.y, self.x + self.width, self.y + self.height)
    }

    pub fn bbox_values(&self) -> [f64; 4] {
        let (x0, y0, x1, y1) = self.bbox();
        [x0, y0, x1, y1]
    }
}

/// The planned sheet.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub drawer_w: f64,
    pub drawer_h: f64,
    pub foam: f64,
    pub clearance: f64,
    pub web: f64,
    pub pockets: Vec<SheetPocket>,
}

/// A refusal: the message names the offending tool and both sizes.
#[derive(Clone, Debug)]
pub struct Refusal(pub String);

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A tool's ring set: the outer ring plus its interior rings, in millimetres.
type RingSet = (Vec<(f64, f64)>, Vec<Vec<(f64, f64)>>);

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

/// Shoelace area of a closed ring.
fn ring_area(ring: &[(f64, f64)]) -> f64 {
    let mut sum = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        sum += a.0 * b.1 - b.0 * a.1;
    }
    sum / 2.0
}

fn rotate90(pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    pts.iter().map(|(x, y)| (-*y, *x)).collect()
}

/// Normalise a ring to its own bounding-box origin; returns the ring and its (w, h).
fn normalise(pts: &[(f64, f64)]) -> (Vec<(f64, f64)>, f64, f64) {
    let min_x = pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let min_y = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_x = pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let max_y = pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    (
        pts.iter().map(|(x, y)| (x - min_x, y - min_y)).collect(),
        max_x - min_x,
        max_y - min_y,
    )
}

/// The pocket ring set: the outline (with its interior rings) grown by the clearance.
fn pocket_rings(tool: &SheetTool, clearance: f64) -> Option<RingSet> {
    let prepared =
        sporvaerk_geom::smooth::prepare_outline(&tool.outer, tool.smoothed, tool.smooth_level);
    if prepared.len() < 3 {
        return None;
    }
    let holes_p: Vec<Vec<Point>> = tool
        .holes
        .iter()
        .filter(|h| h.len() >= 3)
        .cloned()
        .collect();
    let (outer_p, holes_p) = if clearance > 0.0 {
        sporvaerk_geom::bridge::offset_points_outline(&prepared, &holes_p, clearance)?
    } else {
        (prepared, holes_p)
    };
    Some((
        outer_p.iter().map(|p| (p.x, p.y)).collect(),
        holes_p
            .iter()
            .map(|r| r.iter().map(|p| (p.x, p.y)).collect())
            .collect(),
    ))
}

/// Place every tool on a shelf-packed sheet (deterministic: input order, 0 then 90 turns,
/// a new row when neither fits the current row; the web is kept between pockets and edges).
pub fn plan(
    drawer_w: f64,
    drawer_h: f64,
    foam: f64,
    clearance: f64,
    web: f64,
    tools: &[SheetTool],
) -> Result<Sheet, Refusal> {
    let usable_w = drawer_w - 2.0 * web;
    let usable_h = drawer_h - 2.0 * web;
    if usable_w <= 0.0 || usable_h <= 0.0 {
        return Err(Refusal(format!(
            "drawer {drawer_w} x {drawer_h} mm leaves no room inside a {web} mm web"
        )));
    }

    struct Variant {
        outer: Vec<(f64, f64)>,
        w: f64,
        h: f64,
        holes: Vec<Vec<(f64, f64)>>,
        area: f64,
    }
    let mut prepared: Vec<(&SheetTool, [Variant; 2])> = Vec::new();
    for tool in tools {
        let (outer_v, holes_v) = pocket_rings(tool, clearance)
            .ok_or_else(|| Refusal(format!("{}: outline produced no pocket", tool.source)))?;
        let mut area = ring_area(&outer_v);
        for h in &holes_v {
            area -= ring_area(h).abs();
        }
        let base_outer: Vec<(f64, f64)> = outer_v.clone();
        let base_holes: Vec<Vec<(f64, f64)>> = holes_v.clone();

        let mut variants: Vec<Variant> = Vec::new();
        for rotation in [0, 90] {
            let r_outer: Vec<(f64, f64)> = if rotation == 0 {
                base_outer.clone()
            } else {
                rotate90(&base_outer)
            };
            let (outer_n, w, h) = normalise(&r_outer);
            let min_x = r_outer.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
            let min_y = r_outer.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
            let holes_n: Vec<Vec<(f64, f64)>> = base_holes
                .iter()
                .map(|ring| {
                    let r_ring: Vec<(f64, f64)> = if rotation == 0 {
                        ring.clone()
                    } else {
                        rotate90(ring)
                    };
                    r_ring.iter().map(|(x, y)| (x - min_x, y - min_y)).collect()
                })
                .collect();
            variants.push(Variant {
                outer: outer_n,
                w,
                h,
                holes: holes_n,
                area,
            });
        }
        let mut it = variants.into_iter();
        let v0 = it.next().unwrap();
        let v1 = it.next().unwrap();
        prepared.push((tool, [v0, v1]));
    }

    let mut pockets: Vec<SheetPocket> = Vec::new();
    let mut cursor_x = 0.0f64;
    let mut cursor_y = 0.0f64;
    let mut row_h = 0.0f64;
    for (tool, [v0, v1]) in prepared {
        let variants = [&v0, &v1];
        let rotations = [0i32, 90i32];
        let mut placed: Option<(i32, &Variant, f64, f64)> = None;
        for new_row in [false, true] {
            for k in 0..2 {
                let v = variants[k];
                if v.w > usable_w + EPS || v.h > usable_h + EPS {
                    continue;
                }
                let (nx, ny) = if new_row {
                    (0.0, cursor_y + if row_h > 0.0 { row_h + web } else { 0.0 })
                } else {
                    (cursor_x + if cursor_x > 0.0 { web } else { 0.0 }, cursor_y)
                };
                if nx + v.w <= usable_w + EPS && ny + v.h <= usable_h + EPS {
                    placed = Some((rotations[k], v, nx, ny));
                    break;
                }
            }
            if placed.is_some() {
                break;
            }
        }
        let Some((rotation, v, nx, ny)) = placed else {
            let clean_w = v0.w;
            let clean_h = v0.h;
            if clean_w > usable_w + EPS && clean_h > usable_h + EPS {
                return Err(Refusal(format!(
                    "{}: tool {:.1} x {:.1} mm (with {} mm clearance) is larger than drawer {} x {} mm",
                    tool.source, clean_w, clean_h, clearance, drawer_w, drawer_h
                )));
            }
            return Err(Refusal(format!(
                "{}: tool {:.1} x {:.1} mm (with {} mm clearance) cannot be placed in drawer {} x {} mm with a {} mm web",
                tool.source, clean_w, clean_h, clearance, drawer_w, drawer_h, web
            )));
        };
        let (px, py) = (web + nx, web + ny);
        pockets.push(SheetPocket {
            source: tool.source.clone(),
            rotation,
            x: px,
            y: py,
            width: v.w,
            height: v.h,
            area: v.area,
            points: v.outer.iter().map(|(x, y)| (x + px, y + py)).collect(),
            holes: v
                .holes
                .iter()
                .map(|ring| ring.iter().map(|(x, y)| (x + px, y + py)).collect())
                .collect(),
        });
        if ny == cursor_y {
            cursor_x = nx + v.w;
            row_h = row_h.max(v.h);
        } else {
            cursor_x = nx + v.w;
            cursor_y = ny;
            row_h = v.h;
        }
    }

    Ok(Sheet {
        drawer_w,
        drawer_h,
        foam,
        clearance,
        web,
        pockets,
    })
}

/// Assert every pocket lies inside the panel and every pair is at least `web` apart.
pub fn check_separation(sheet: &Sheet) -> Result<(), String> {
    let w = sheet.web;
    for p in &sheet.pockets {
        let (x0, y0, x1, y1) = p.bbox();
        if x0 < w - 1e-4
            || y0 < w - 1e-4
            || x1 > sheet.drawer_w - w + 1e-4
            || y1 > sheet.drawer_h - w + 1e-4
        {
            return Err(format!(
                "{}: pocket ({x0}, {y0}, {x1}, {y1}) violates the panel or web margin",
                p.source
            ));
        }
    }
    for (i, a) in sheet.pockets.iter().enumerate() {
        let (ax0, ay0, ax1, ay1) = a.bbox();
        for b in &sheet.pockets[i + 1..] {
            let (bx0, by0, bx1, by1) = b.bbox();
            let gap_x = (bx0 - ax1).max(ax0 - bx1).max(0.0);
            let gap_y = (by0 - ay1).max(ay0 - by1).max(0.0);
            if gap_x.max(gap_y) < w - 1e-4 {
                return Err(format!(
                    "{} and {}: gap {:.3} mm is closer than the {} mm web",
                    a.source,
                    b.source,
                    gap_x.max(gap_y),
                    w
                ));
            }
        }
    }
    Ok(())
}

/// The manifest as JSON (the same fields the legacy `manifest.json` carried).
pub fn manifest(sheet: &Sheet) -> serde_json::Value {
    use serde_json::json;
    json!({
        "drawer": { "width": sheet.drawer_w, "height": sheet.drawer_h },
        "foam_mm": sheet.foam,
        "clearance_mm": sheet.clearance,
        "web_mm": sheet.web,
        "panel": { "width": sheet.drawer_w, "height": sheet.drawer_h },
        "page": {
            "width": sheet.drawer_w,
            "height": sheet.drawer_h + CHECK_STRIP_MM,
            "panel_y": CHECK_STRIP_MM,
            "check_strip_mm": CHECK_STRIP_MM,
        },
        "rulers": RULERS.iter().map(|r| json!({
            "name": r.name,
            "length_mm": round4(r.length_mm),
            "major_mm": round4(r.major_mm),
            "x": RULER_X0,
            "y": r.y_mm,
        })).collect::<Vec<_>>(),
        "layers": ["panel", "pocket", "label"],
        "units": "mm",
        "pockets": sheet.pockets.iter().enumerate().map(|(i, p)| json!({
            "source": p.source,
            "index": i,
            "rotation_deg": p.rotation,
            "x": round4(p.x),
            "y": round4(p.y),
            "bbox": p.bbox_values().iter().map(|v| round4(*v)).collect::<Vec<_>>(),
            "width": round4(p.width),
            "height": round4(p.height),
            "area_mm2": round4(p.area),
            "hole_count": p.holes.len(),
            "points": p.points.iter().map(|(x, y)| [round4(*x), round4(*y)]).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}

fn stem(source: &str) -> String {
    let name = source.rsplit('/').next().unwrap_or(source);
    name.rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(name)
        .to_string()
}

/// The DXF cut file: one closed panel rectangle, one closed LWPOLYLINE per pocket (+ holes),
/// a label TEXT per pocket. Layers: panel (7), pocket (1), label (3); units millimetres.
pub fn write_dxf(sheet: &Sheet) -> String {
    let mut out = String::new();
    fn pair(out: &mut String, c: i32, v: &str) {
        out.push_str(&format!("{c}\n{v}\n"));
    }
    fn poly(out: &mut String, pts: &[(f64, f64)], layer: &str) {
        out.push_str(&format!("0\nLWPOLYLINE\n8\n{layer}\n"));
        out.push_str(&format!("90\n{}\n70\n1\n", pts.len()));
        for (x, y) in pts {
            out.push_str(&format!("10\n{x:.4}\n20\n{y:.4}\n"));
        }
    }
    pair(&mut out, 0, "SECTION");
    pair(&mut out, 2, "HEADER");
    pair(&mut out, 9, "$ACADVER");
    pair(&mut out, 1, "AC1024");
    pair(&mut out, 9, "$INSUNITS");
    pair(&mut out, 70, "4");
    pair(&mut out, 9, "$MEASUREMENT");
    pair(&mut out, 70, "1");
    pair(&mut out, 0, "ENDSEC");
    pair(&mut out, 0, "SECTION");
    pair(&mut out, 2, "TABLES");
    pair(&mut out, 0, "TABLE");
    pair(&mut out, 2, "LAYER");
    pair(&mut out, 70, "3");
    for (name, color) in [("panel", 7), ("pocket", 1), ("label", 3)] {
        pair(&mut out, 0, "LAYER");
        pair(&mut out, 2, name);
        pair(&mut out, 70, "0");
        pair(&mut out, 62, &color.to_string());
        pair(&mut out, 6, "CONTINUOUS");
    }
    pair(&mut out, 0, "ENDTAB");
    pair(&mut out, 0, "ENDSEC");
    pair(&mut out, 0, "SECTION");
    pair(&mut out, 2, "ENTITIES");
    let panel = [
        (0.0, 0.0),
        (sheet.drawer_w, 0.0),
        (sheet.drawer_w, sheet.drawer_h),
        (0.0, sheet.drawer_h),
    ];
    poly(&mut out, &panel, "panel");
    for p in &sheet.pockets {
        poly(&mut out, &p.points, "pocket");
        for ring in &p.holes {
            poly(&mut out, ring, "pocket");
        }
        let label = if p.rotation != 0 {
            format!("{} {}deg", stem(&p.source), p.rotation)
        } else {
            stem(&p.source)
        };
        let label: String = label.chars().take(40).collect();
        let height = (p.height / 4.0).clamp(2.0, 5.0);
        let y = if p.y + p.height + 7.0 < sheet.drawer_h {
            p.y + p.height + 1.5
        } else {
            p.y + p.height - 6.0
        };
        pair(&mut out, 0, "TEXT");
        pair(&mut out, 8, "label");
        pair(&mut out, 10, &format!("{:.4}", p.x + 1.0));
        pair(&mut out, 20, &format!("{y:.4}"));
        pair(&mut out, 40, &format!("{height:.4}"));
        pair(&mut out, 1, &label);
    }
    pair(&mut out, 0, "ENDSEC");
    pair(&mut out, 0, "EOF");
    out
}

/// The printable SVG page: the panel on top, the check strip (instruction + two rulers) below.
/// Page coordinates are y-up millimetres; the SVG flips y about the page height.
pub fn write_svg(sheet: &Sheet) -> String {
    let w = sheet.drawer_w;
    let panel_h = sheet.drawer_h;
    let page_h = panel_h + CHECK_STRIP_MM;
    let sy = |y_page: f64| page_h - y_page;
    let fmt = |v: f64| format!("{v:.4}");
    let pts = |points: &[(f64, f64)]| -> String {
        points
            .iter()
            .map(|(x, y)| format!("{:.4},{:.4}", x, sy(CHECK_STRIP_MM + y)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut lines: Vec<String> = Vec::new();
    lines.push("<?xml version=\"1.0\" encoding=\"UTF-8\"?>".into());
    lines.push(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}mm\" height=\"{}mm\" viewBox=\"0 0 {} {}\">",
        fmt(w),
        fmt(page_h),
        fmt(w),
        fmt(page_h)
    ));
    lines.push(format!(
        "  <title>sporvaerk foam cut sheet {} x {} mm, foam {} mm, print at 100%</title>",
        fmt(w),
        fmt(panel_h),
        fmt(sheet.foam)
    ));
    lines.push(format!(
        "  <rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.4\"/>",
        fmt(w),
        fmt(panel_h)
    ));
    for p in &sheet.pockets {
        lines.push(format!(
            "  <polygon points=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.4\"/>",
            pts(&p.points)
        ));
        for ring in &p.holes {
            lines.push(format!(
                "  <polygon points=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.4\"/>",
                pts(ring)
            ));
        }
        lines.push(format!(
            "  <text x=\"{}\" y=\"{}\" font-size=\"4\" fill=\"black\">{}</text>",
            fmt(p.x + 1.0),
            fmt(sy(CHECK_STRIP_MM + p.y + 1.0)),
            stem(&p.source)
        ));
    }
    lines.push("  <g id=\"check-strip\">".into());
    lines.push(format!(
        "    <text x=\"{}\" y=\"{}\" font-size=\"2.6\" fill=\"black\">{}</text>",
        RULER_X0,
        fmt(sy(20.6)),
        CHECK_INSTRUCTION
    ));
    for r in &RULERS {
        let x1 = RULER_X0;
        let x2 = RULER_X0 + r.length_mm;
        let y = r.y_mm;
        lines.push(format!(
            "    <line id=\"{}\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"black\" stroke-width=\"0.3\"/>",
            r.line_id,
            fmt(x1),
            fmt(sy(y)),
            fmt(x2),
            fmt(sy(y))
        ));
        let n_major = (r.length_mm / r.major_mm).round() as i32;
        let n_minor = (r.major_mm / r.minor_mm).round() as i32;
        for j in 0..=n_major {
            let xj = x1 + f64::from(j) * r.major_mm;
            lines.push(format!(
                "    <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"black\" stroke-width=\"0.3\"/>",
                fmt(xj),
                fmt(sy(y)),
                fmt(xj),
                fmt(sy(y + 3.6))
            ));
            let label = if (r.major_mm - 25.4).abs() < 1e-9 {
                format!("{j}")
            } else {
                format!("{}", f64::from(j) * r.major_mm)
            };
            lines.push(format!(
                "    <text x=\"{}\" y=\"{}\" font-size=\"2.4\" text-anchor=\"middle\" fill=\"black\">{}</text>",
                fmt(xj),
                fmt(sy(y - 2.0)),
                label
            ));
            if j == n_major {
                continue;
            }
            for k in 1..n_minor {
                let xk = xj + f64::from(k) * r.minor_mm;
                if xk > x2 + 1e-6 {
                    break;
                }
                lines.push(format!(
                    "    <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"black\" stroke-width=\"0.3\"/>",
                    fmt(xk),
                    fmt(sy(y)),
                    fmt(xk),
                    fmt(sy(y + 1.8))
                ));
            }
        }
        lines.push(format!(
            "    <text x=\"{}\" y=\"{}\" font-size=\"2.6\" fill=\"black\">{}</text>",
            fmt(x2 + 4.0),
            fmt(sy(y - 0.8)),
            r.name
        ));
    }
    lines.push("  </g>".into());
    lines.push("</svg>".into());
    let mut s = lines.join("\n");
    s.push('\n');
    s
}
