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

/// The base deck: one `base_unit` per cell, composed. A full cell is the same solid every
/// time, so each distinct `(w, h)` is built once and cloned into every position — building
/// all 15 of a 3×5 grid from scratch costs 28.9 ms, one build plus 15 clones costs 2.1 ms and
/// gives the same triangles. A fractional grid's end cells get their own size bucket.
pub fn base_deck(x_cells: &[(f64, f64)], y_cells: &[(f64, f64)]) -> Manifold {
    // key the unit by its cell size, rounded to 1e-6 so float noise from the layout (cx, cw)
    // arithmetic does not defeat the match
    let key = |w: f64, h: f64| ((w * 1e6).round() as i64, (h * 1e6).round() as i64);
    let mut cache: Vec<((i64, i64), Manifold)> = Vec::new();
    let mut units: Vec<Manifold> = Vec::with_capacity(x_cells.len() * y_cells.len());
    for (cy, ch) in y_cells {
        for (cx, cw) in x_cells {
            let k = key(*cw, *ch);
            let unit = match cache.iter().find(|(kk, _)| *kk == k) {
                Some((_, m)) => m.clone(),
                None => {
                    let m = base_unit(cw - 0.5, ch - 0.5);
                    cache.push((k, m.clone()));
                    m
                }
            };
            units.push(unit.translate(Vec3::new(*cx, *cy, 0.0)));
        }
    }
    Manifold::compose(&units)
}

/// The base deck with its magnet holes: a full cell's base unit has its four magnet holes
/// drilled ONCE and the drilled unit is cloned into every full cell. Measured on a 3x5x4
/// bin: the global 60-hole difference over the finished body costs 47.7 ms, one drilled
/// unit cloned per cell 37.6 ms, same 17 004 triangles and same volume to 1e-6. Partial
/// cells (a fractional grid) keep their own undrilled bucket: the global rule drills full
/// cells only, and a partial cell is not centred on a full-cell magnet position.
pub fn base_deck_magnets(
    x_cells: &[(f64, f64)],
    y_cells: &[(f64, f64)],
    spec: &BinSpec,
) -> Manifold {
    let r = spec.magnet_diameter / 2.0;
    let segs = sporvaerk_core::arc_segments(r, sporvaerk_core::CURVE_TOLERANCE_MM) as i32;
    let mag = Manifold::cylinder(spec.magnet_depth, r, r, segs);
    let mut holes4 = Vec::with_capacity(4);
    for (dx, dy) in [(-13.0, -13.0), (13.0, -13.0), (13.0, 13.0), (-13.0, 13.0)] {
        holes4.push(mag.clone().translate(Vec3::new(dx, dy, 0.0)));
    }
    let mags4 = Manifold::compose(&holes4);

    let key = |w: f64, h: f64| ((w * 1e6).round() as i64, (h * 1e6).round() as i64);
    let mut cache: Vec<((i64, i64), Manifold)> = Vec::new();
    let mut units: Vec<Manifold> = Vec::with_capacity(x_cells.len() * y_cells.len());
    for (cy, ch) in y_cells {
        for (cx, cw) in x_cells {
            let k = key(*cw, *ch);
            let unit = match cache.iter().find(|(kk, _)| *kk == k) {
                Some((_, m)) => m.clone(),
                None => {
                    let m = base_unit(cw - 0.5, ch - 0.5);
                    let m = if (*cw - GF_GRID).abs() < 0.01 && (*ch - GF_GRID).abs() < 0.01 {
                        m.difference(&mags4)
                    } else {
                        m
                    };
                    cache.push((k, m.clone()));
                    m
                }
            };
            units.push(unit.translate(Vec3::new(*cx, *cy, 0.0)));
        }
    }
    Manifold::compose(&units)
}

/// The shell: base units for every cell plus the wall body up to the wall top.
///
/// The base units are pairwise disjoint (each cell is inset 0.5 mm inside its 42 mm slot), so
/// they are composed into one deck rather than CSG-unioned (measured 19.8 ms for the union vs
/// 2.3 ms for the compose over the same 15 units). The wall overlaps that deck and stays a
/// real boolean union.
pub fn build_shell(spec: &BinSpec) -> Manifold {
    let height = spec.height_units * GF_HEIGHT_UNIT;
    let outer_w = spec.grid_x * GF_GRID - 0.5;
    let outer_h = spec.grid_y * GF_GRID - 0.5;

    let x_cells = base_cell_layout(spec.grid_x, GF_GRID);
    let y_cells = base_cell_layout(spec.grid_y, GF_GRID);

    let deck = if spec.magnets {
        base_deck_magnets(&x_cells, &y_cells, spec)
    } else {
        base_deck(&x_cells, &y_cells)
    };
    let cs_wall = rounded_rect(outer_w, outer_h, GF_CORNER_R);
    let wall =
        extrude(&cs_wall, height - GF_BASE_HEIGHT).translate(Vec3::new(0.0, 0.0, GF_BASE_HEIGHT));
    deck.union(&wall)
}

/// The stacking-lip ring: the lip block minus its inner notch. The notch is what makes the
/// lip the stepped profile instead of a plain collar.
///
/// Exposed so the build and the oracle test share one definition of the lip.
pub fn lip_ring(outer_w: f64, outer_h: f64, wall_top_z: f64) -> Manifold {
    let lip_total = LIP_D0 + LIP_D1 + LIP_D2;
    let notch_depth_below = LIP_D3 + LIP_D4;
    let cs = rounded_rect(outer_w, outer_h, GF_CORNER_R);
    let lip_solid = extrude(&cs, lip_total).translate(Vec3::new(0.0, 0.0, wall_top_z));
    let notch = stacking_lip_notch(outer_w, outer_h).translate(Vec3::new(
        0.0,
        0.0,
        wall_top_z - notch_depth_below,
    ));
    lip_solid.difference(&notch)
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
    body.union(&lip_ring(outer_w, outer_h, wall_top_z))
}

/// The shell with its stacking lip, in the order the build wants it: the wall and the lip are
/// both small solids, so they are united first (a ~1 700-triangle result) and that upper body
/// is united onto the composed deck once. Measured on a 3x5x4 magnets+lip bin: the old order
/// (deck ∪ wall, then the lip ring into the 16k-triangle body) 33.7–39.2 ms, this order
/// 27.7–29.5 ms, same 17 004 triangles, same volume 713336.584824, symmetric difference zero.
pub fn build_shell_with_lip(spec: &BinSpec) -> Manifold {
    let height = spec.height_units * GF_HEIGHT_UNIT;
    let outer_w = spec.grid_x * GF_GRID - 0.5;
    let outer_h = spec.grid_y * GF_GRID - 0.5;

    let x_cells = base_cell_layout(spec.grid_x, GF_GRID);
    let y_cells = base_cell_layout(spec.grid_y, GF_GRID);
    let deck = if spec.magnets {
        base_deck_magnets(&x_cells, &y_cells, spec)
    } else {
        base_deck(&x_cells, &y_cells)
    };

    let cs_wall = rounded_rect(outer_w, outer_h, GF_CORNER_R);
    let wall =
        extrude(&cs_wall, height - GF_BASE_HEIGHT).translate(Vec3::new(0.0, 0.0, GF_BASE_HEIGHT));

    let upper = if spec.stacking_lip {
        wall.union(&lip_ring(outer_w, outer_h, height))
    } else {
        wall
    };
    deck.union(&upper)
}

/// The magnet holes: a drilled cylinder under every full cell corner, 13 mm in from the cell
/// centre. The cutter is exactly its depth: the top is coplanar with the base face and the
/// kernel cuts that exactly (no overshoot constant).
///
/// The cylinders are pairwise disjoint (the corners of a 42 mm cell are 26 mm apart, the
/// holes 6 mm wide), so they are **composed** rather than CSG-unioned: a union over 60
/// non-touching solids is the single most expensive step of the whole bin build (measured
/// 92 ms of 185 ms), while compose concatenates them in ~2.5 ms with the identical triangle
/// count, volume and bounds.
pub fn make_magnet_holes(spec: &BinSpec) -> Manifold {
    magnet_cutter_composed(spec)
}

/// The magnet-hole cutter built by `Manifold::compose` over its disjoint cylinders. Exposed so
/// the build and its tests share one definition of the cutter.
pub fn magnet_cutter_composed(spec: &BinSpec) -> Manifold {
    let r = spec.magnet_diameter / 2.0;
    let depth = spec.magnet_depth;
    let segs = sporvaerk_core::arc_segments(r, sporvaerk_core::CURVE_TOLERANCE_MM) as i32;
    // one cylinder, cloned and translated 4x per cell (building 60 costs 1.9 ms vs 0.87)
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
            for (dx, dy) in [(-13.0, -13.0), (13.0, -13.0), (13.0, 13.0), (-13.0, 13.0)] {
                holes.push(mag.clone().translate(Vec3::new(cx + dx, cy + dy, 0.0)));
            }
        }
    }
    if holes.is_empty() {
        return Manifold::empty();
    }
    // composed, not unioned: the holes never touch each other
    Manifold::compose(&holes)
}
