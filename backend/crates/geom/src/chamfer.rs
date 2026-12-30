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
use crate::spec::{BinSpec, Pocket};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::Vec3;
use manifold_rust::manifold::Manifold;

/// The chamfer width actually cut: the requested size, clamped to `pocket_depth - 1` so a
/// shallow cutout keeps a floor under its bevel.
pub fn effective_chamfer(chamfer_size: f64, pocket_depth: f64) -> f64 {
    chamfer_size.min((pocket_depth - 1.0).max(0.0))
}

/// The stair the stacked slabs of a bevel leave, mm: under a print layer, so the bevel reads as
/// the 45-degree wall it is.
const BEVEL_STEP_MM: f64 = 0.1;

/// The most slabs one bevel stacks: a 4 mm chamfer is 24 slabs of 0.167 mm rather than 40 of
/// 0.1 mm, which halves the build (0.77 s -> 0.5 s) with the stair still under a layer.
const MAX_BEVEL_SLABS: usize = 24;

/// One feature's top-edge bevel: its cross-section offset outward by `chamfer` at the top face,
/// tapering back to the section at the chamfer's floor — a 45-degree wall of the same width all
/// the way round.
///
/// Manifold can only scale an extrusion affinely, and a scale is not an offset on anything but
/// a rectangle or a circle: on the 42 x 142 mm plier outline a 2 mm scale is 0.01 mm wide along
/// the long sides and 2.47 mm at the ends. So the taper is a stack of thin slabs, each the
/// section offset at that slab's own depth.
pub fn bevel(cs: &CrossSection, chamfer: f64, wall_top_z: f64) -> Option<Manifold> {
    if cs.area() <= 0.0 || chamfer <= 0.0 {
        return None;
    }
    let slabs = ((chamfer / BEVEL_STEP_MM).ceil() as usize).clamp(1, MAX_BEVEL_SLABS);
    let h = chamfer / slabs as f64;
    let mut parts: Vec<Manifold> = Vec::with_capacity(slabs);
    for k in 0..slabs {
        // slab k spans depth [k*h, (k+1)*h] below the top face; its section is the offset at
        // the slab's bottom (the narrower one), so the bevel never cuts wider than 45 degrees
        let off = chamfer - (k as f64 + 1.0) * h;
        // miter joins, the same join the pocket's own clearance offset takes: sharp corners
        // and the section's own vertex count, so a slab costs one ring and not an arc fan
        let ring = if off <= 1e-12 {
            cs.clone()
        } else {
            cs.offset_with_params(off, 2, 2.0, 0)
        };
        if ring.is_empty() || ring.area() <= 0.0 {
            continue;
        }
        parts.push(
            crate::shell::extrude(&ring.to_polygons(), h).translate(Vec3::new(
                0.0,
                0.0,
                wall_top_z - (k as f64 + 1.0) * h,
            )),
        );
    }
    if parts.is_empty() {
        return None;
    }
    let solid = if parts.len() == 1 {
        parts.pop()?
    } else {
        Manifold::batch_boolean(&parts, manifold_rust::types::OpType::Add)
    };
    if solid.is_empty() { None } else { Some(solid) }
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
    bevel(&cs, eff, wall_top_z)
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
