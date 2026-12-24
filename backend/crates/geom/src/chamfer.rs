//! Top-edge chamfers: a tapered bevel cut down from the bin's top face around every pocket
//! and cut.
//!
//! The bevel offsets a feature's cross-section outward by the chamfer width and extrudes a
//! frustum from that wider outline at the top face down to the original outline at the
//! chamfer's floor (`scale_top` = the offset bounds over the original bounds). The bevel is
//! clamped per feature to `pocket_depth - 1` so a shallow cutout cannot punch through its
//! own floor, and a profiled pocket's bevel floor is its shallowest band.
//!
//! A cut's bevel is built in `cuts::make_cut_chamfers` from the same outline primitive.

use crate::pocket::{interior_rect, pocket_section};
use crate::shell::extrude_scaled;
use crate::spec::{BinSpec, Pocket};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;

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
    let solid = extrude_scaled(&polys, chamfer, (ow / iw, oh / ih));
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

/// Clip a cutter batch to the bin interior prism: a channel never breaches the wall. The
/// prism spans from `wall_top_z - max_depth - 1` for `max_depth + 2`.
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
