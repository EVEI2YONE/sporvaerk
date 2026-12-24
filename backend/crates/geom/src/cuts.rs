//! Cuts: the scoops that let a finger lift a tool out of its pocket, and the bin-level
//! channels that join several pockets. One cutter per shape, all built from the one plan
//! outline primitive in `sporvaerk-core`.
//!
//! A cut is placed in the frame its owner defines (the bin layout frame: millimetres from
//! the bin's top-left, y down) and mirrored into the solid frame the same way a pocket is.
//!
//! Tessellation is a tolerance (`CURVE_TOLERANCE_MM`), not a segment count: a small radius
//! gets few segments and a large one gets more, and every chord stays within the tolerance of
//! the true arc.
//!
//! Cutters are cut to exactly their depth: the top face sits flush with the bin's top face.
//! A coplanar difference is exact in the kernel (measured: a 40 × 20 × 20 pocket cut
//! 16000.000000 mm³ with the cutter's top exactly at the wall top, watertight), so there is
//! no overshoot constant.

use crate::shell::{extrude, extrude_scaled};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;
use sporvaerk_core::{
    CURVE_TOLERANCE_MM, Cut, CutShape, Point, arc_segments, corner_segments, resolve_pocket_depth,
    sphere_dish_depth, sphere_rim_radius,
};

/// A rounded rectangle outline, `w` × `h`, corner radius `r`, centred at the origin, with
/// enough segments per corner to hold `CURVE_TOLERANCE_MM`. A zero radius is a plain
/// four-point rectangle (no degenerate corner points).
pub fn rounded_rect_pts(w: f64, h: f64, r: f64) -> Vec<Vec2> {
    let r = r.clamp(0.0, w.min(h) / 2.0);
    if r <= 1e-9 {
        let (hw, hh) = (w / 2.0, h / 2.0);
        return vec![
            Vec2::new(-hw, -hh),
            Vec2::new(hw, -hh),
            Vec2::new(hw, hh),
            Vec2::new(-hw, hh),
        ];
    }
    let n = corner_segments(r, CURVE_TOLERANCE_MM);
    let cx = w / 2.0 - r;
    let cy = h / 2.0 - r;
    let mut pts = Vec::with_capacity(4 * n);
    for (i, (ox, oy)) in [(-cx, -cy), (cx, -cy), (cx, cy), (-cx, cy)]
        .iter()
        .enumerate()
    {
        let base = i as f64 * std::f64::consts::FRAC_PI_2 + std::f64::consts::PI;
        for j in 0..n {
            let a = base + j as f64 * (std::f64::consts::FRAC_PI_2 / n as f64);
            pts.push(Vec2::new(ox + r * a.cos(), oy + r * a.sin()));
        }
    }
    pts
}

fn signed_area(pts: &[Vec2]) -> f64 {
    let mut s = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        s += a.x * b.y - b.x * a.y;
    }
    s / 2.0
}

fn ensure_ccw(mut pts: Vec<Vec2>) -> Vec<Vec2> {
    if signed_area(&pts) < 0.0 {
        pts.reverse();
    }
    pts
}

/// A section from an outline, with the winding normalised so the Positive fill sees a region.
fn section(pts: &[Vec2]) -> CrossSection {
    CrossSection::new(vec![ensure_ccw(pts.to_vec())])
}

/// The plan outline of a cut as a cross-section centred at the origin, rotated like the cut.
/// None for the volume shapes (a ball dish, a drill): they have no flat outline of their own.
pub fn cut_section(cut: &Cut) -> Option<CrossSection> {
    let o = cut.plan_outline()?;
    let pts = rounded_rect_pts(o.width, o.height, o.corner_radius);
    let mut cs = section(&pts);
    if cut.rotation != 0.0 {
        cs = cs.rotate(-cut.rotation);
    }
    Some(cs)
}

/// The rim radius a ball dish's top-edge bevel sits on.
pub fn dish_rim_radius(radius: f64, depth: f64) -> f64 {
    sphere_rim_radius(radius, sphere_dish_depth(radius, depth)).max(0.05)
}

/// The bottom fillet radius of the filleted-rectangle cutter: a third of the width, never
/// more than half the depth.
fn filleted_rect_radius(width: f64, pocket_depth: f64) -> f64 {
    (width / 3.0).min(pocket_depth / 2.0).max(0.0)
}

/// An x/z profile for a rectangle whose two bottom corners are filleted; the closing edge
/// makes the flat floor. Returned counter-clockwise.
fn rounded_bottom_rect_profile(width: f64, depth: f64, fillet_r: f64) -> Vec<Vec2> {
    let w = width.max(0.01);
    let d = depth.max(0.01);
    let hw = w / 2.0;
    let r = fillet_r.max(0.0).min(hw).min(d);
    if r <= 1e-6 {
        let pts = vec![
            Vec2::new(hw, 0.0),
            Vec2::new(hw, d),
            Vec2::new(-hw, d),
            Vec2::new(-hw, 0.0),
        ];
        return ensure_ccw(pts);
    }
    // a quarter arc at the same tolerance as every other curve
    let n = corner_segments(r, CURVE_TOLERANCE_MM);
    let mut pts: Vec<Vec2> = Vec::new();
    pts.push(Vec2::new(hw - r, 0.0));
    let (rcx, rcy) = (hw - r, r);
    for j in 1..=n {
        let a = -std::f64::consts::FRAC_PI_2 + j as f64 * (std::f64::consts::FRAC_PI_2 / n as f64);
        pts.push(Vec2::new(rcx + r * a.cos(), rcy + r * a.sin()));
    }
    pts.push(Vec2::new(hw, d));
    pts.push(Vec2::new(-hw, d));
    let (lcx, lcy) = (-hw + r, r);
    for j in 0..=n {
        let a = std::f64::consts::PI + j as f64 * (std::f64::consts::FRAC_PI_2 / n as f64);
        pts.push(Vec2::new(lcx + r * a.cos(), lcy + r * a.sin()));
    }
    ensure_ccw(pts)
}

/// Build the cutter for one cut, in the solid frame (centred, y up). `to_solid` converts a
/// layout-frame point to the solid frame; `depth` is the resolved pocket depth.
///
/// Returns None when the cut would be empty.
pub fn cut_cutter(
    cut: &Cut,
    depth: f64,
    wall_top_z: f64,
    to_solid: &dyn Fn(Point) -> Point,
) -> Option<Manifold> {
    let centre = to_solid(Point { x: cut.x, y: cut.y });
    let (fx, fy) = (centre.x, centre.y);

    match cut.shape {
        CutShape::Circle => {
            let dish = sphere_dish_depth(cut.radius, depth);
            // the ball sits so its bottom is on the pocket floor: its centre is r above it
            let sphere_z = wall_top_z - dish + cut.radius;
            let segs = arc_segments(cut.radius, CURVE_TOLERANCE_MM) as i32;
            Some(Manifold::sphere(cut.radius, segs).translate(Vec3::new(fx, fy, sphere_z)))
        }
        CutShape::Cylinder => {
            let r = cut.radius;
            let segs = arc_segments(r, CURVE_TOLERANCE_MM) as i32;
            Some(Manifold::cylinder(depth, r, r, segs).translate(Vec3::new(
                fx,
                fy,
                wall_top_z - depth,
            )))
        }
        CutShape::FilletedRectangle => {
            let w = cut
                .width
                .filter(|w| *w > 0.0)
                .unwrap_or(cut.radius * 2.0)
                .max(0.01);
            let h = cut
                .height
                .filter(|h| *h > 0.0)
                .unwrap_or(cut.radius * 2.0)
                .max(0.01);
            let r = filleted_rect_radius(w, depth);
            let profile = rounded_bottom_rect_profile(w, depth, r);
            let cs = section(&profile);
            let polygons = cs.to_polygons();
            let solid = extrude(&polygons, h);
            if solid.is_empty() {
                return None;
            }
            Some(
                solid
                    .rotate(90.0, 0.0, 0.0)
                    .translate(Vec3::new(0.0, h / 2.0, wall_top_z - depth))
                    .rotate(0.0, 0.0, -cut.rotation)
                    .translate(Vec3::new(fx, fy, 0.0)),
            )
        }
        shape => {
            // one outline family: square, rectangle, stadium, rounded square
            let cs = cut_section(cut)?;
            let _ = shape;
            let polygons = cs.to_polygons();
            let solid = extrude(&polygons, depth);
            if solid.is_empty() {
                return None;
            }
            Some(solid.translate(Vec3::new(fx, fy, wall_top_z - depth)))
        }
    }
}

/// The cutter for a cut's top-edge bevel: the outline (or the dish rim, or the drill radius)
/// grown by `chamfer` at the top face and tapering back to its own outline.
pub fn cut_chamfer(
    cut: &Cut,
    depth: f64,
    chamfer: f64,
    wall_top_z: f64,
    to_solid: &dyn Fn(Point) -> Point,
) -> Option<Manifold> {
    if chamfer <= 0.0 {
        return None;
    }
    let cs = match cut_section(cut) {
        Some(cs) => cs,
        None => {
            let r = if cut.shape == CutShape::Circle {
                dish_rim_radius(cut.radius, depth)
            } else {
                cut.radius
            };
            let segs = arc_segments(r, CURVE_TOLERANCE_MM) as i32;
            CrossSection::circle(r, segs)
        }
    };
    let centre = to_solid(Point { x: cut.x, y: cut.y });
    let outer = cs.offset(chamfer);
    if outer.is_empty() || outer.area() <= 0.0 {
        return None;
    }
    let ib = cs.bounds();
    let ob = outer.bounds();
    let iw = (ib.max.x - ib.min.x).max(1e-6);
    let ih = (ib.max.y - ib.min.y).max(1e-6);
    let ow = (ob.max.x - ob.min.x).max(1e-6);
    let oh = (ob.max.y - ob.min.y).max(1e-6);
    let polys = cs.to_polygons();
    if polys.is_empty() {
        return None;
    }
    let solid = extrude_scaled(&polys, chamfer, (ow / iw, oh / ih));
    if solid.is_empty() {
        return None;
    }
    Some(solid.translate(Vec3::new(centre.x, centre.y, wall_top_z - chamfer)))
}

/// Resolve the depth a cut is made at: its own override, else the placement's override, else
/// the bin's cutout depth; floored at 5 mm and capped at `max_depth`.
pub fn resolve_depth(
    cut_override: Option<f64>,
    placement_override: Option<f64>,
    cutout_depth: f64,
    max_depth: f64,
) -> f64 {
    let base = cut_override.or(placement_override).unwrap_or(cutout_depth);
    resolve_pocket_depth(Some(base), None, cutout_depth, max_depth)
}

/// The batch union of every cut's cutter.
pub fn make_cuts(
    cuts: &[Cut],
    wall_top_z: f64,
    max_depth: f64,
    cutout_depth: f64,
    placement_override: Option<f64>,
    to_solid: &dyn Fn(Point) -> Point,
) -> Option<Manifold> {
    let mut cutters = Vec::new();
    for c in cuts {
        let depth = resolve_depth(
            c.depth_override,
            placement_override,
            cutout_depth,
            max_depth,
        );
        if let Some(m) = cut_cutter(c, depth, wall_top_z, to_solid) {
            cutters.push(m);
        }
    }
    if cutters.is_empty() {
        None
    } else {
        Some(Manifold::batch_boolean(
            &cutters,
            manifold_rust::types::OpType::Add,
        ))
    }
}

/// The batch union of every cut's top-edge bevel, clamped per cut to `depth - 1`.
pub fn make_cut_chamfers(
    cuts: &[Cut],
    placement_override: Option<f64>,
    cutout_depth: f64,
    chamfer_size: f64,
    max_depth: f64,
    wall_top_z: f64,
    to_solid: &dyn Fn(Point) -> Point,
) -> Option<Manifold> {
    let mut cutters = Vec::new();
    for c in cuts {
        let depth = resolve_depth(
            c.depth_override,
            placement_override,
            cutout_depth,
            max_depth,
        );
        let eff = chamfer_size.min((depth - 1.0).max(0.0));
        if eff <= 0.0 {
            continue;
        }
        if let Some(m) = cut_chamfer(c, depth, eff, wall_top_z, to_solid) {
            cutters.push(m);
        }
    }
    if cutters.is_empty() {
        None
    } else {
        Some(Manifold::batch_boolean(
            &cutters,
            manifold_rust::types::OpType::Add,
        ))
    }
}
