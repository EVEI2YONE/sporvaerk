//! Top-edge chamfers: a tapered bevel cut down from the bin's top face around every pocket
//! and finger hole.
//!
//! The legacy generator offsets the pocket's cross-section outward by the chamfer width and
//! extrudes a frustum from that wider outline at the top face down to the original outline at
//! the chamfer's floor (`scale_top` = the offset bounds over the original bounds). The bevel
//! is clamped per feature to `pocket_depth - 1` so a shallow cutout cannot punch through its
//! own floor, and a profiled pocket's bevel floor is its shallowest band.
//!
//! A finger hole's chamfer is the same frustum around the hole's outline: its plan outline
//! for the flat shapes, the dish rim radius for a ball dish, the hole radius for a drill.

use crate::holes::{
    rounded_rect_pts, rounded_square_radius, sphere_dish_depth, sphere_rim_radius, stadium_pts,
};
use crate::pocket::{interior_rect, pocket_section};
use crate::shell::{CIRCLE_SEGS, ROUND_SEGS, extrude_scaled};
use crate::spec::{BinSpec, FingerHole, FingerHoleShape, Pocket};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;
use sporvaerk_core::Point;

/// The chamfer width actually cut: the requested size, clamped to `pocket_depth - 1` so a
/// shallow cutout keeps a floor under its bevel.
pub fn effective_chamfer(chamfer_size: f64, pocket_depth: f64) -> f64 {
    chamfer_size.min((pocket_depth - 1.0).max(0.0))
}

/// The tapered frustum for one feature's section: grown by `chamfer` at the top face, tapering
/// back to the section at the chamfer's floor. The section is centred on its bounding-box
/// midpoint so the taper expands uniformly. None when the section or its offset is empty.
fn frustum(cs: &CrossSection, chamfer: f64, wall_top_z: f64) -> Option<Manifold> {
    if cs.area() <= 0.0 {
        return None;
    }
    let bounds = cs.bounds();
    let outer = cs.offset(chamfer);
    if outer.is_empty() || outer.area() <= 0.0 {
        return None;
    }
    let ob = outer.bounds();
    let icx = (bounds.min.x + bounds.max.x) / 2.0;
    let icy = (bounds.min.y + bounds.max.y) / 2.0;
    let iw = (bounds.max.x - bounds.min.x).max(1e-6);
    let ih = (bounds.max.y - bounds.min.y).max(1e-6);
    let ow = (ob.max.x - ob.min.x).max(1e-6);
    let oh = (ob.max.y - ob.min.y).max(1e-6);
    let centred = cs.translate(Vec2::new(-icx, -icy));
    let polys = centred.to_polygons();
    if polys.is_empty() {
        return None;
    }
    let solid = extrude_scaled(&polys, chamfer + 0.01, (ow / iw, oh / ih));
    if solid.is_empty() {
        return None;
    }
    Some(solid.translate(Vec3::new(icx, icy, wall_top_z - chamfer)))
}

/// One pocket's top-edge chamfer: the outline (holes included) offset outward and extruded as
/// a frustum down from the top face. `floor_depth` is the pocket's own depth, or the
/// shallowest band when it is profiled.
pub fn pocket_chamfer(
    p: &Pocket,
    spec: &BinSpec,
    chamfer_size: f64,
    floor_depth: f64,
    wall_top_z: f64,
    outer_w: f64,
    outer_h: f64,
) -> Option<Manifold> {
    let eff = effective_chamfer(chamfer_size, floor_depth);
    if eff <= 0.0 {
        return None;
    }
    let clip = interior_rect(spec);
    let cs = pocket_section(p, outer_w, outer_h, &clip)?;
    frustum(&cs, eff, wall_top_z)
}

/// The plan outline of a finger hole as a cross-section centred at the origin, or None when
/// the shape has no flat outline (a ball dish, a drill).
pub fn hole_section(fh: &FingerHole) -> Option<CrossSection> {
    let w = fh.width.unwrap_or(fh.radius * 2.0);
    let h = fh.height.unwrap_or(fh.radius * 2.0);
    let pts: Vec<Vec2> = match fh.shape {
        FingerHoleShape::Circle | FingerHoleShape::Cylinder => return None,
        FingerHoleShape::Square => {
            let s = fh.radius;
            vec![
                Vec2::new(-s, -s),
                Vec2::new(s, -s),
                Vec2::new(s, s),
                Vec2::new(-s, s),
            ]
        }
        FingerHoleShape::Rectangle | FingerHoleShape::FilletedRectangle => {
            let (hw, hh) = (w / 2.0, h / 2.0);
            vec![
                Vec2::new(-hw, -hh),
                Vec2::new(hw, -hh),
                Vec2::new(hw, hh),
                Vec2::new(-hw, hh),
            ]
        }
        FingerHoleShape::Stadium => stadium_pts(w, h, CIRCLE_SEGS),
        FingerHoleShape::RoundedSquare => {
            let r = rounded_square_radius(w, h, fh.corner_radius);
            rounded_rect_pts(w, h, r, CIRCLE_SEGS)
        }
    };
    let mut cs = CrossSection::new(vec![pts]);
    if fh.rotation != 0.0 {
        cs = cs.rotate(-fh.rotation);
    }
    Some(cs)
}

/// The chamfer cutter for every finger hole of a placement, in the solid frame.
pub fn finger_hole_chamfers(
    holes: &[FingerHole],
    placement_override: Option<f64>,
    cutout_depth: f64,
    chamfer_size: f64,
    max_depth: f64,
    wall_top_z: f64,
    to_solid: &dyn Fn(Point) -> Point,
) -> Option<Manifold> {
    let mut cutters: Vec<Manifold> = Vec::new();
    for fh in holes {
        let pocket_depth = crate::holes::resolve_depth(
            fh.depth_override,
            placement_override,
            cutout_depth,
            max_depth,
        );
        let eff = effective_chamfer(chamfer_size, pocket_depth);
        if eff <= 0.0 {
            continue;
        }
        let cs = match hole_section(fh) {
            Some(cs) => cs,
            None => {
                let r = if fh.shape == FingerHoleShape::Circle {
                    // the chamfer ring sits on the dish rim, not on the ball equator
                    sphere_rim_radius(fh.radius, sphere_dish_depth(fh.radius, pocket_depth))
                        .max(0.05)
                } else {
                    fh.radius
                };
                CrossSection::circle(r, ROUND_SEGS)
            }
        };
        let centre = to_solid(Point { x: fh.x, y: fh.y });
        let outer = cs.offset(eff);
        if outer.is_empty() || outer.area() <= 0.0 {
            continue;
        }
        let ib = cs.bounds();
        let ob = outer.bounds();
        let iw = (ib.max.x - ib.min.x).max(1e-6);
        let ih = (ib.max.y - ib.min.y).max(1e-6);
        let ow = (ob.max.x - ob.min.x).max(1e-6);
        let oh = (ob.max.y - ob.min.y).max(1e-6);
        let polys = cs.to_polygons();
        if polys.is_empty() {
            continue;
        }
        let solid = extrude_scaled(&polys, eff + 0.01, (ow / iw, oh / ih));
        if solid.is_empty() {
            continue;
        }
        cutters.push(solid.translate(Vec3::new(centre.x, centre.y, wall_top_z - eff)));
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

/// Clip a cutter batch to the bin interior prism: a channel never breaches the wall. The
/// prism spans `max_depth + 2` from `wall_top_z - max_depth - 1`, the legacy clip.
pub fn clip_to_interior(
    cutter: Manifold,
    clip: &CrossSection,
    wall_top_z: f64,
    max_depth: f64,
) -> Option<Manifold> {
    let polys = clip.to_polygons();
    if polys.is_empty() {
        return None;
    }
    let prism = crate::shell::extrude(&polys, max_depth + 2.0).translate(Vec3::new(
        0.0,
        0.0,
        wall_top_z - max_depth - 1.0,
    ));
    let clipped = cutter.intersection(&prism);
    if clipped.is_empty() {
        None
    } else {
        Some(clipped)
    }
}
