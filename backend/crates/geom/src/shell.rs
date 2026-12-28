//! The Gridfinity shell: base units, wall body, stacking lip and magnet holes.
//!
//! Numbers are the upstream Gridfinity spec: 42 mm grid, 7 mm height unit, 4.75 mm base, a
//! 0.5 mm footprint clearance.

use crate::spec::BinSpec;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;
use manifold_rust::types::{OpType, Polygons};
use std::f64::consts::{FRAC_PI_2, PI};

pub const GF_GRID: f64 = 42.0;
pub const GF_HEIGHT_UNIT: f64 = 7.0;
pub const GF_BASE_HEIGHT: f64 = 4.75;
pub const GF_CORNER_R: f64 = 3.75;

// base layer heights, bottom to top
pub const BASE_H_BOT: f64 = 0.8;
pub const BASE_H_MID: f64 = 1.8;
pub const BASE_H_TOP: f64 = 2.15;

// stacking lip profile
pub const LIP_D0: f64 = 1.9;
pub const LIP_D1: f64 = 1.8;
pub const LIP_D2: f64 = 0.7;
pub const LIP_D3: f64 = 1.2;
pub const LIP_D4: f64 = LIP_D0 + LIP_D2;

/// Magnet hole centres sit this far from the cell centre along each axis, mm.
const MAGNET_OFFSET: f64 = 13.0;
/// The widest magnet hole that keeps a 1 mm wall inside the bottom face of a cell's foot.
pub const MAX_MAGNET_DIAMETER: f64 =
    2.0 * ((GF_GRID - 0.5) / 2.0 - BASE_H_TOP - BASE_H_BOT - MAGNET_OFFSET - 1.0);

/// The deepest pocket a bin of this height takes: the wall top less the base and a 2 mm floor.
pub fn max_pocket_depth(height_units: f64) -> f64 {
    height_units * GF_HEIGHT_UNIT - GF_BASE_HEIGHT - 2.0
}

/// A rounded rectangle centred at the origin, counter-clockwise. Corners are tessellated to
/// `sporvaerk_core::CURVE_TOLERANCE_MM`: a large corner radius gets more segments, a small
/// one fewer, so the chord error is the same everywhere.
pub fn rounded_rect(w: f64, h: f64, r: f64) -> Polygons {
    let n = sporvaerk_core::corner_segments(r, sporvaerk_core::CURVE_TOLERANCE_MM);
    let cx = w / 2.0 - r;
    let cy = h / 2.0 - r;
    let mut pts = Vec::with_capacity(4 * n);
    let corners = [(-cx, -cy), (cx, -cy), (cx, cy), (-cx, cy)];
    for (i, (ox, oy)) in corners.iter().enumerate() {
        let base = i as f64 * FRAC_PI_2 + PI;
        for j in 0..n {
            let a = base + j as f64 * FRAC_PI_2 / n as f64;
            pts.push(Vec2::new(ox + r * a.cos(), oy + r * a.sin()));
        }
    }
    vec![pts]
}

/// Extrude a cross-section straight up the z axis from z = 0.
pub fn extrude(polygons: &Polygons, height: f64) -> Manifold {
    Manifold::extrude(polygons, height, 0, 0.0, Vec2::new(1.0, 1.0))
}

/// Extrude with a top scale (a taper): `scale` multiplies the top cross-section.
pub fn extrude_scaled(polygons: &Polygons, height: f64, scale: (f64, f64)) -> Manifold {
    Manifold::extrude(polygons, height, 0, 0.0, Vec2::new(scale.0, scale.1))
}

/// One Gridfinity base unit: a stepped, tapered foot from z = 0 to the base height.
pub fn base_unit(outer_w: f64, outer_h: f64) -> Manifold {
    let mid_w = outer_w - 2.0 * BASE_H_TOP;
    let mid_h = outer_h - 2.0 * BASE_H_TOP;
    let bot_w = mid_w - 2.0 * BASE_H_BOT;
    let bot_h = mid_h - 2.0 * BASE_H_BOT;
    let r = GF_CORNER_R;

    let cs_bot = rounded_rect(bot_w, bot_h, r);
    let cs_mid = rounded_rect(mid_w, mid_h, r);

    let l0 = extrude_scaled(&cs_bot, BASE_H_BOT, (mid_w / bot_w, mid_h / bot_h));
    let l1 = extrude(&cs_mid, BASE_H_MID).translate(Vec3::new(0.0, 0.0, BASE_H_BOT));
    let l2 = extrude_scaled(&cs_mid, BASE_H_TOP, (outer_w / mid_w, outer_h / mid_h))
        .translate(Vec3::new(0.0, 0.0, BASE_H_BOT + BASE_H_MID));

    Manifold::batch_boolean(&[l0, l1, l2], OpType::Add)
}

/// The inner notch of the stacking lip: a stepped solid subtracted from the lip block.
pub fn stacking_lip_notch(outer_w: f64, outer_h: f64) -> Manifold {
    let r = GF_CORNER_R;
    let nw_inner = outer_w - 2.0 * (LIP_D0 + LIP_D2);
    let nh_inner = outer_h - 2.0 * (LIP_D0 + LIP_D2);
    let nw_mid = outer_w - 2.0 * LIP_D0;
    let nh_mid = outer_h - 2.0 * LIP_D0;

    let cs_outer = rounded_rect(outer_w, outer_h, r);
    let cs_inner = rounded_rect(nw_inner, nh_inner, r);
    let cs_mid = rounded_rect(nw_mid, nh_mid, r);

    let mut z = 0.0;
    let l0 = extrude_scaled(&cs_outer, LIP_D4, (nw_inner / outer_w, nh_inner / outer_h));
    z += LIP_D4;
    let l1 = extrude(&cs_inner, LIP_D3).translate(Vec3::new(0.0, 0.0, z));
    z += LIP_D3;
    let l2 = extrude_scaled(&cs_inner, LIP_D2, (nw_mid / nw_inner, nh_mid / nh_inner))
        .translate(Vec3::new(0.0, 0.0, z));
    z += LIP_D2;
    let l3 = extrude(&cs_mid, LIP_D1).translate(Vec3::new(0.0, 0.0, z));
    z += LIP_D1;
    let l4 = extrude_scaled(&cs_mid, LIP_D0, (outer_w / nw_mid, outer_h / nh_mid))
        .translate(Vec3::new(0.0, 0.0, z));

    Manifold::batch_boolean(&[l0, l1, l2, l3, l4], OpType::Add)
}

/// Cell centres and widths along one axis. Integer grids give equal cells; fractional ones
/// end with a partial cell.
pub fn base_cell_layout(grid_units: f64, cell_size: f64) -> Vec<(f64, f64)> {
    let total = grid_units * GF_GRID;
    let n_cells = (total / cell_size - 1e-9).ceil() as i32;
    let mut cells = Vec::new();
    for i in 0..n_cells {
        let w = cell_size.min(total - i as f64 * cell_size);
        if w < 1.0 {
            break;
        }
        let cx = i as f64 * cell_size + w / 2.0 - total / 2.0;
        cells.push((cx, w));
    }
    cells
}

/// The bin's centre along an axis in the layout frame: cell centres sit at
/// `(i + 0.5) * 42` from the top-left corner.
pub fn cell_centre(ix: i32) -> f64 {
    (ix as f64 + 0.5) * GF_GRID
}

/// The shell: base units for every cell plus the wall body up to the wall top.
pub fn build_shell(spec: &BinSpec) -> Manifold {
    let height = spec.height_units * GF_HEIGHT_UNIT;
    let outer_w = spec.grid_x * GF_GRID - 0.5;
    let outer_h = spec.grid_y * GF_GRID - 0.5;

    let x_cells = base_cell_layout(spec.grid_x, GF_GRID);
    let y_cells = base_cell_layout(spec.grid_y, GF_GRID);

    let mut parts = Vec::new();
    for (cy, ch) in &y_cells {
        for (cx, cw) in &x_cells {
            parts.push(base_unit(cw - 0.5, ch - 0.5).translate(Vec3::new(*cx, *cy, 0.0)));
        }
    }
    let cs_wall = rounded_rect(outer_w, outer_h, GF_CORNER_R);
    parts.push(
        extrude(&cs_wall, height - GF_BASE_HEIGHT).translate(Vec3::new(0.0, 0.0, GF_BASE_HEIGHT)),
    );
    Manifold::batch_boolean(&parts, OpType::Add)
}

/// Add the stacking lip to the body.
pub fn add_lip_features(
    body: Manifold,
    spec: &BinSpec,
    outer_w: f64,
    outer_h: f64,
    wall_top_z: f64,
) -> Manifold {
    if !spec.stacking_lip {
        return body;
    }
    let lip_total = LIP_D0 + LIP_D1 + LIP_D2;
    let notch_depth_below = LIP_D3 + LIP_D4;
    let cs_wall_lip = rounded_rect(outer_w, outer_h, GF_CORNER_R);
    let lip_solid = extrude(&cs_wall_lip, lip_total).translate(Vec3::new(0.0, 0.0, wall_top_z));
    let notch = stacking_lip_notch(outer_w, outer_h).translate(Vec3::new(
        0.0,
        0.0,
        wall_top_z - notch_depth_below,
    ));
    body.union(&lip_solid.difference(&notch))
}

/// Magnet holes: a drilled cylinder of `magnet_depth` under every full cell corner, 13 mm
/// in from the cell centre. The cutter is exactly its depth: the top is coplanar with the
/// base face and the kernel cuts that exactly (no overshoot constant).
pub fn make_magnet_holes(spec: &BinSpec) -> Manifold {
    let r = spec.magnet_diameter / 2.0;
    let depth = spec.magnet_depth;
    let segs = sporvaerk_core::arc_segments(r, sporvaerk_core::CURVE_TOLERANCE_MM) as i32;
    let mag = Manifold::cylinder(depth, r, r, segs);

    let x_cells = base_cell_layout(spec.grid_x, GF_GRID);
    let y_cells = base_cell_layout(spec.grid_y, GF_GRID);
    let x_full: Vec<(f64, f64)> = x_cells
        .iter()
        .copied()
        .filter(|(_, cw)| (cw - GF_GRID).abs() < 0.01)
        .collect();
    let y_full: Vec<(f64, f64)> = y_cells
        .iter()
        .copied()
        .filter(|(_, ch)| (ch - GF_GRID).abs() < 0.01)
        .collect();
    if x_full.is_empty() || y_full.is_empty() {
        return Manifold::empty();
    }

    let grid_ix = spec.grid_x.ceil() as i32;
    let grid_iy = spec.grid_y.ceil() as i32;
    let mut holes = Vec::new();
    for iy in 0..grid_iy {
        for ix in 0..grid_ix {
            let cx = cell_centre(ix) - spec.grid_x * GF_GRID / 2.0;
            let cy = cell_centre(iy) - spec.grid_y * GF_GRID / 2.0;
            if !x_full.iter().any(|(fx, _)| (cx - fx).abs() < 0.01) {
                continue;
            }
            if !y_full.iter().any(|(fy, _)| (cy - fy).abs() < 0.01) {
                continue;
            }
            let o = MAGNET_OFFSET;
            for (dx, dy) in [(-o, -o), (o, -o), (o, o), (-o, o)] {
                holes.push(mag.clone().translate(Vec3::new(cx + dx, cy + dy, 0.0)));
            }
        }
    }
    if holes.is_empty() {
        return Manifold::empty();
    }
    Manifold::batch_boolean(&holes, OpType::Add)
}
