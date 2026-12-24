//! Finger holes: the scoop cuts that let a finger lift a tool out of its pocket.
//!
//! The legacy generator makes seven shapes, each cut at the resolved pocket depth (its own
//! override, else the parent placement's, else the bin's cutout depth; floored at 5 mm and
//! capped at `wall_top_z - GF_BASE_HEIGHT - 2`):
//!
//! - `circle` — a **ball dish**: a sphere of the hole's radius lowered so its bottom sits on
//!   the pocket floor, so the dish reaches the same depth as every other cutout. The depth is
//!   capped at `2r - min(0.5, r)` so the ball never becomes tangent to the surface.
//! - `cylinder` — a drilled hole of the hole's radius.
//! - `square` — a cube of side `2·radius`.
//! - `rectangle` — a cube of `width` × `height`.
//! - `filleted_rectangle` — a rectangle cutter with its two bottom edges filleted
//!   (`r = min(w/3, depth/2)`), extruded along its length.
//! - `stadium` — a capsule outline extruded through the depth.
//! - `rounded_square` — a rounded rectangle outline extruded through the depth.
//!
//! A finger hole is placed in the tool's own frame (the same frame as the outline); the
//! hole's centre is shifted to the bin's layout frame and mirrored into the solid frame the
//! same way a pocket is.

use crate::shell::{CIRCLE_SEGS, ROUND_SEGS, extrude};
use crate::spec::{FingerHole, FingerHoleShape};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;
use sporvaerk_core::{Point, resolve_pocket_depth};

/// The rim margin a ball dish keeps so it stays open at the surface, mm.
pub const SPHERE_RIM_MARGIN_MM: f64 = 0.5;

/// The depth a ball dish reaches: the resolved pocket depth, capped at the ball's diameter
/// less the rim margin (at exactly 2r the ball would be tangent to the surface, no opening).
pub fn sphere_dish_depth(radius: f64, pocket_depth: f64) -> f64 {
    pocket_depth.min(2.0 * radius - SPHERE_RIM_MARGIN_MM.min(radius))
}

/// The opening radius of a ball dish where it meets the top surface.
pub fn sphere_rim_radius(radius: f64, depth: f64) -> f64 {
    let drop = depth - radius;
    (radius * radius - drop * drop).max(0.0).sqrt()
}

/// The bottom fillet radius of the filleted-rectangle cutter.
fn filleted_rect_radius(width: f64, pocket_depth: f64) -> f64 {
    (width / 3.0).min(pocket_depth / 2.0).max(0.0)
}

/// A rounded rectangle outline, `w` × `h`, corner radius `r`, centred at the origin. `segs`
/// points per full circle: each corner gets `max(3, segs/4)` points, the legacy rule.
pub fn rounded_rect_pts(w: f64, h: f64, r: f64, segs: usize) -> Vec<Vec2> {
    let n = (segs / 4).max(3);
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

/// A stadium (capsule) outline of overall `w` × `h`, centred at the origin: two semicircles of
/// diameter `min(w, h)` joined by the straight section along the longer axis.
pub fn stadium_pts(w: f64, h: f64, segs: usize) -> Vec<Vec2> {
    let n = (segs / 4).max(4);
    let mut pts: Vec<Vec2> = Vec::new();
    if w >= h {
        let r = h / 2.0;
        let half = (w - h) / 2.0;
        for j in 0..=n {
            let a = -std::f64::consts::FRAC_PI_2 + j as f64 * std::f64::consts::PI / n as f64;
            pts.push(Vec2::new(half + r * a.cos(), r * a.sin()));
        }
        for j in 0..=n {
            let a = std::f64::consts::FRAC_PI_2 + j as f64 * std::f64::consts::PI / n as f64;
            pts.push(Vec2::new(-half + r * a.cos(), r * a.sin()));
        }
    } else {
        let r = w / 2.0;
        let half = (h - w) / 2.0;
        for j in 0..=n {
            let a = j as f64 * std::f64::consts::PI / n as f64;
            pts.push(Vec2::new(r * a.cos(), half + r * a.sin()));
        }
        for j in 0..=n {
            let a = std::f64::consts::PI + j as f64 * std::f64::consts::PI / n as f64;
            pts.push(Vec2::new(r * a.cos(), -half + r * a.sin()));
        }
    }
    pts
}

/// The plan-view corner radius of a rounded square: the given radius (clamped to half the
/// short side), or 20 % of the short side when none is given.
pub fn rounded_square_radius(width: f64, height: f64, corner_radius: Option<f64>) -> f64 {
    let short = width.max(0.01).min(height.max(0.01));
    let r = corner_radius.unwrap_or(0.2 * short);
    r.max(0.0).min(short / 2.0)
}

/// An x/z profile for a rectangle whose two bottom corners are filleted; the closing edge
/// makes the flat floor. Returned counter-clockwise.
fn rounded_bottom_rect_profile(width: f64, depth: f64, fillet_r: f64, segs: usize) -> Vec<Vec2> {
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
    let n = (segs / 8).max(4);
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

/// Build the cutter for one finger hole, in the solid frame (centred, y up). `to_solid`
/// converts a layout-frame point to the solid frame. `depth` is the resolved pocket depth.
///
/// Returns None when the shape is one the generator has no cutter for, or when the cut would
/// be empty.
pub fn finger_hole_cutter(
    fh: &FingerHole,
    depth: f64,
    wall_top_z: f64,
    to_solid: &dyn Fn(Point) -> Point,
) -> Option<Manifold> {
    let centre = to_solid(Point { x: fh.x, y: fh.y });
    let (fx, fy) = (centre.x, centre.y);

    match fh.shape {
        FingerHoleShape::Circle => {
            let r = fh.radius;
            let dish = sphere_dish_depth(r, depth);
            // the ball sits so its bottom is on the pocket floor: its centre is r above it
            let sphere_z = wall_top_z - dish + r;
            Some(Manifold::sphere(r, ROUND_SEGS).translate(Vec3::new(fx, fy, sphere_z)))
        }
        FingerHoleShape::Cylinder => {
            let r = fh.radius;
            Some(
                Manifold::cylinder(depth + 0.01, r, r, ROUND_SEGS).translate(Vec3::new(
                    fx,
                    fy,
                    wall_top_z - depth,
                )),
            )
        }
        FingerHoleShape::Square => {
            let size = fh.radius * 2.0;
            let cut_z = wall_top_z - depth / 2.0;
            Some(
                Manifold::cube(Vec3::new(size, size, depth + 0.01), true)
                    .rotate(0.0, 0.0, -fh.rotation)
                    .translate(Vec3::new(fx, fy, cut_z)),
            )
        }
        FingerHoleShape::Rectangle => {
            let w = fh.width.unwrap_or(fh.radius * 2.0);
            let h = fh.height.unwrap_or(fh.radius * 2.0);
            let cut_z = wall_top_z - depth / 2.0;
            Some(
                Manifold::cube(Vec3::new(w, h, depth + 0.01), true)
                    .rotate(0.0, 0.0, -fh.rotation)
                    .translate(Vec3::new(fx, fy, cut_z)),
            )
        }
        FingerHoleShape::FilletedRectangle => {
            let w = (fh.width.unwrap_or(fh.radius * 2.0)).max(0.01);
            let h = (fh.height.unwrap_or(fh.radius * 2.0)).max(0.01);
            let z_margin = 0.005;
            let profile_depth = depth + z_margin * 2.0;
            let length = h;
            let r = filleted_rect_radius(w, depth);
            let profile = rounded_bottom_rect_profile(w, profile_depth, r, CIRCLE_SEGS);
            let cs = section(&profile);
            let polygons = cs.to_polygons();
            let solid = extrude(&polygons, length);
            if solid.is_empty() {
                return None;
            }
            Some(
                solid
                    .rotate(90.0, 0.0, 0.0)
                    .translate(Vec3::new(0.0, length / 2.0, wall_top_z - depth - z_margin))
                    .rotate(0.0, 0.0, -fh.rotation)
                    .translate(Vec3::new(fx, fy, 0.0)),
            )
        }
        FingerHoleShape::Stadium | FingerHoleShape::RoundedSquare => {
            let w = fh.width.unwrap_or(fh.radius * 2.0);
            let h = fh.height.unwrap_or(fh.radius * 2.0);
            let pts = match fh.shape {
                FingerHoleShape::Stadium => stadium_pts(w, h, CIRCLE_SEGS),
                _ => {
                    let r = rounded_square_radius(w, h, fh.corner_radius);
                    rounded_rect_pts(w, h, r, CIRCLE_SEGS)
                }
            };
            let mut cs = section(&pts);
            if fh.rotation != 0.0 {
                let rad = -fh.rotation.to_radians();
                let (s, c) = (rad.sin(), rad.cos());
                cs = cs.warp(|p| {
                    let (x, y) = (p.x, p.y);
                    p.x = x * c - y * s;
                    p.y = x * s + y * c;
                });
            }
            let polygons = cs.to_polygons();
            let solid = extrude(&polygons, depth + 0.01);
            if solid.is_empty() {
                return None;
            }
            Some(solid.translate(Vec3::new(fx, fy, wall_top_z - depth)))
        }
    }
}

/// Resolve the depth a hole is cut at: its own override, else the placement's override, else
/// the bin's cutout depth; floored at 5 mm and capped at `max_depth`.
pub fn resolve_depth(
    hole_override: Option<f64>,
    placement_override: Option<f64>,
    cutout_depth: f64,
    max_depth: f64,
) -> f64 {
    let base = hole_override.or(placement_override).unwrap_or(cutout_depth);
    resolve_pocket_depth(Some(base), None, cutout_depth, max_depth)
}

/// The batch union of every finger hole's cutter.
pub fn make_finger_holes(
    holes: &[FingerHole],
    wall_top_z: f64,
    max_depth: f64,
    cutout_depth: f64,
    placement_override: Option<f64>,
    to_solid: &dyn Fn(Point) -> Point,
) -> Option<Manifold> {
    let mut cutters = Vec::new();
    for fh in holes {
        let depth = resolve_depth(
            fh.depth_override,
            placement_override,
            cutout_depth,
            max_depth,
        );
        if let Some(c) = finger_hole_cutter(fh, depth, wall_top_z, to_solid) {
            cutters.push(c);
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
