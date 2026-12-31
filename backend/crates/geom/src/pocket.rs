//! Pocket cutters: one flat extrusion, or one prism per depth band for a profiled tool.

use crate::shell::extrude;
use crate::spec::{BinSpec, Pocket};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;
use manifold_rust::types::OpType;
use sporvaerk_core::{
    Band, MIN_POCKET_DEPTH_MM, ThicknessStation, cap_bands, depth_bands, resolve_pocket_depth,
};

/// The inset of the pocket clip rectangle: the wall thickness, or the lip's inward reach.
pub fn bin_interior_inset(wall_thickness: f64, stacking_lip: bool) -> f64 {
    sporvaerk_core::bin_interior_inset(wall_thickness, stacking_lip)
}

/// The clip rectangle of the bin interior, as a cross-section in the solid's frame.
pub fn interior_rect(spec: &BinSpec) -> CrossSection {
    let outer_w = spec.grid_x * crate::shell::GF_GRID - 0.5;
    let outer_h = spec.grid_y * crate::shell::GF_GRID - 0.5;
    let inset =
        sporvaerk_core::interior_inset(spec.wall_thickness, spec.stacking_lip, spec.margin_mm);
    let hw = outer_w / 2.0 - inset;
    let hh = outer_h / 2.0 - inset;
    CrossSection::from_polygon_with_fill_rule(
        vec![
            Vec2::new(-hw, -hh),
            Vec2::new(hw, -hh),
            Vec2::new(hw, hh),
            Vec2::new(-hw, hh),
        ],
        2,
    )
}

/// The pocket outline as a cross-section in the solid's frame, clipped to the interior.
/// Returns None when nothing of the outline survives the clip.
pub fn pocket_section(
    p: &Pocket,
    outer_w: f64,
    outer_h: f64,
    clip: &CrossSection,
) -> Option<CrossSection> {
    if p.points.len() < 3 {
        return None;
    }
    let mut rings: Vec<Vec<Vec2>> = Vec::new();
    rings.push(
        p.points
            .iter()
            .map(|pt| {
                let q = crate::layout_to_solid(*pt, outer_w, outer_h);
                Vec2::new(q.x, q.y)
            })
            .collect(),
    );
    for hole in &p.holes {
        if hole.len() >= 3 {
            rings.push(
                hole.iter()
                    .map(|pt| {
                        let q = crate::layout_to_solid(*pt, outer_w, outer_h);
                        Vec2::new(q.x, q.y)
                    })
                    .collect(),
            );
        }
    }
    // The solid mirrors y, which flips the winding of every ring. `CrossSection::new` is a
    // Positive-fill union: an outer ring must be CCW and a hole CW there or the region is
    // empty. Normalise each ring's winding before building the section.
    for (i, ring) in rings.iter_mut().enumerate() {
        let area = signed_area(ring);
        let want_ccw = i == 0;
        if (area > 0.0) != want_ccw {
            ring.reverse();
        }
    }
    let cs = CrossSection::new(rings);
    if cs.area() <= 0.0 {
        return None;
    }
    let clipped = cs.intersection(clip);
    if clipped.area() <= 0.0 {
        return None;
    }
    // the clip can split the outline: keep the largest piece
    let pieces = clipped.decompose();
    if pieces.len() <= 1 {
        Some(clipped)
    } else {
        pieces
            .into_iter()
            .max_by(|a, b| a.area().partial_cmp(&b.area()).unwrap())
    }
}

/// The depth bands for a pocket with a profile, capped at its ceiling. None when the pocket
/// is flat (no profile, or every band equals the ceiling).
pub fn profile_bands(
    p: &Pocket,
    spec: &BinSpec,
    max_depth: f64,
    outer_w: f64,
    outer_h: f64,
) -> Option<Vec<Band>> {
    let profile = p.profile.as_ref()?;
    if profile.stations.is_empty() || profile.t_max <= 0.0 {
        return None;
    }
    // the axis is in the tool frame; the solid mirrors y, so the angle negates
    let a = -profile.axis_deg.to_radians();
    let (c, s) = (a.cos(), a.sin());
    let us: Vec<f64> = p
        .points
        .iter()
        .map(|pt| {
            let q = crate::layout_to_solid(*pt, outer_w, outer_h);
            q.x * c + q.y * s
        })
        .collect();
    let u_min = us.iter().cloned().fold(f64::INFINITY, f64::min);
    let u_max = us.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = u_max - u_min;
    if span <= 1e-9 {
        return None;
    }
    let mut stations: Vec<ThicknessStation> = profile
        .stations
        .iter()
        .map(|st| ThicknessStation {
            u: u_min + st.f.clamp(0.0, 1.0) * span,
            thickness_mm: st.thickness_mm,
        })
        .collect();
    stations.sort_by(|a, b| a.u.partial_cmp(&b.u).unwrap());
    let bands = depth_bands(&stations, profile.t_max, profile.step_mm);
    let ceiling = resolve_pocket_depth(p.depth_override, None, spec.cutout_depth, max_depth);
    // a tool taller than the cut keeps its shape: its deepest point sits at the cut depth and
    // the rest rises from there, standing that much prouder of the bin
    let over = bands.iter().map(|b| b.depth_mm).fold(ceiling, f64::max) - ceiling;
    let bands: Vec<Band> = bands
        .iter()
        .map(|b| Band {
            depth_mm: b.depth_mm - over,
            ..*b
        })
        .collect();
    let mut capped = cap_bands(&bands, ceiling, profile.step_mm);
    let flat = capped.len() <= 1 && (capped[0].depth_mm - ceiling).abs() < 1e-9;
    if flat && profile.cross.is_empty() {
        return None;
    }
    // the end bands run 1 mm past the pocket, so rounding leaves no sliver at an end
    capped.first_mut()?.u0 = u_min - 1.0;
    capped.last_mut()?.u1 = u_max + 1.0;
    Some(capped)
}

/// Cut the pocket: the flat extrusion, or the union of its depth bands.
pub fn pocket_cutter(
    p: &Pocket,
    spec: &BinSpec,
    wall_top_z: f64,
    max_depth: f64,
    outer_w: f64,
    outer_h: f64,
) -> Option<Manifold> {
    let clip = interior_rect(spec);
    let cs = pocket_section(p, outer_w, outer_h, &clip)?;

    if let Some(bands) = profile_bands(p, spec, max_depth, outer_w, outer_h) {
        let profile = p.profile.as_ref().unwrap();
        let a = -profile.axis_deg.to_radians();
        let (c, s) = (a.cos(), a.sin());
        let reach = 1000.0;
        // the part of the outline between two stations along the axis and two lines beside it
        let slab = |u0: f64, u1: f64, v0: f64, v1: f64| {
            let at = |u: f64, v: f64| Vec2::new(u * c + v * s, u * s - v * c);
            CrossSection::from_polygon_with_fill_rule(
                vec![at(u0, v1), at(u1, v1), at(u1, v0), at(u0, v0)],
                2,
            )
        };
        let mut prisms = Vec::new();
        for b in &bands {
            if b.depth_mm <= 0.0 || b.u1 - b.u0 <= 1e-9 {
                continue;
            }
            let piece = cs.intersection(&slab(b.u0, b.u1, -reach, reach));
            if piece.area() <= 0.0 {
                continue;
            }
            let mut cells = Vec::new();
            if profile.cross.is_empty() {
                cells.push((piece, b.depth_mm));
            } else {
                // the end view's shape, scaled to how wide the tool is here
                let (lo, hi) = piece
                    .to_polygons()
                    .iter()
                    .flatten()
                    .map(|p| p.x * s - p.y * c)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                        (lo.min(v), hi.max(v))
                    });
                let strip = (hi - lo) / profile.cross.len() as f64;
                for (k, rise) in profile.cross.iter().enumerate() {
                    let v0 = lo + k as f64 * strip;
                    let cell = piece.intersection(&slab(b.u0, b.u1, v0, v0 + strip));
                    let depth = (b.depth_mm - rise * (hi - lo)).max(MIN_POCKET_DEPTH_MM);
                    cells.push((cell, depth));
                }
            }
            for (cell, depth) in cells {
                if cell.area() <= 0.0 {
                    continue;
                }
                let prism = extrude(&cell.to_polygons(), depth).translate(Vec3::new(
                    0.0,
                    0.0,
                    wall_top_z - depth,
                ));
                prisms.push(prism);
            }
        }
        if prisms.is_empty() {
            return None;
        }
        return Some(Manifold::batch_boolean(&prisms, OpType::Add));
    }

    let depth = resolve_pocket_depth(p.depth_override, None, spec.cutout_depth, max_depth);
    let solids = cs.to_polygons();
    Some(extrude(&solids, depth).translate(Vec3::new(0.0, 0.0, wall_top_z - depth)))
}

/// Signed area of a closed ring (positive = counter-clockwise).
fn signed_area(ring: &[Vec2]) -> f64 {
    let mut sum = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    sum / 2.0
}
