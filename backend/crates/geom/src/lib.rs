//! Solid modelling: the Gridfinity bin shell, its stacking lip, magnet holes and the cut
//! pockets, as manifolds. The rules (pocket depth, depth bands) come from `sporvaerk-core`;
//! this crate turns a bin spec and a list of pockets into a watertight solid and an STL.

use manifold_rust::linalg::Vec3;
use manifold_rust::manifold::Manifold;
use sporvaerk_core::Point;
use stl::Watertight;

pub mod bridge;
pub mod chamfer;
pub mod holes;
pub mod nest;
pub mod pocket;
pub mod shell;
pub mod smooth;
pub mod spec;
pub mod stl;

pub use bridge::{ToolPocket, ToolProfile, pocket_for_tool};
pub use chamfer::{effective_chamfer, finger_hole_chamfers, pocket_chamfer};
pub use holes::{finger_hole_cutter, make_finger_holes, resolve_depth, sphere_dish_depth};
pub use nest::{NestLayout, NestResult, NestTool, nest_placed_tools};
pub use smooth::{prepare_outline, simplify_outline, smooth_ring};
pub use spec::{BinSpec, DepthProfile, FingerHole, FingerHoleShape, Pocket, ProfileStation};
pub use stl::StlError;

/// A built bin: the manifold plus what the caller needs to report it.
pub struct Bin {
    solid: Manifold,
}

#[derive(Debug, thiserror::Error)]
pub enum GeomError {
    #[error("the solid is not a valid manifold: {0:?}")]
    NotManifold(String),
    #[error("stl: {0}")]
    Stl(#[from] StlError),
}

impl Bin {
    /// The solid's volume in mm³.
    pub fn volume(&self) -> f64 {
        self.solid.volume()
    }

    /// Triangle count of the exported mesh.
    pub fn num_tri(&self) -> usize {
        self.solid.num_tri()
    }

    /// Axis-aligned bounds `[min_x, min_y, min_z, max_x, max_y, max_z]` in mm.
    pub fn bounds(&self) -> [f64; 6] {
        let b = self.solid.bounding_box();
        [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z]
    }

    /// The manifold status: `NoError` for a valid solid.
    pub fn status(&self) -> String {
        format!("{:?}", self.solid.status())
    }

    /// Whether the mesh is closed: every undirected edge is shared by exactly two triangles.
    pub fn is_watertight(&self) -> bool {
        self.solid.get_mesh_gl64(-1).is_watertight()
    }

    /// The solid as a binary STL.
    pub fn stl(&self) -> Result<Vec<u8>, StlError> {
        stl::binary_stl(&self.solid)
    }
}

/// Build the bin: shell, lip, magnets, then every pocket subtracted in one pass.
///
/// Pockets are in the bin's layout frame (millimetres from the bin's top-left corner), the
/// same frame the API and the UI use; `Pocket::to_manifold_frame` converts to the centred,
/// y-up frame the solid is modelled in.
pub fn build_bin(spec: &BinSpec, pockets: &[Pocket]) -> Result<Bin, GeomError> {
    let outer_w = spec.grid_x * shell::GF_GRID - 0.5;
    let outer_h = spec.grid_y * shell::GF_GRID - 0.5;
    let wall_top_z = spec.height_units * shell::GF_HEIGHT_UNIT;

    let mut body = shell::build_shell(spec);
    body = shell::add_lip_features(body, spec, outer_w, outer_h, wall_top_z);

    let mut cutters: Vec<Manifold> = Vec::new();
    if spec.magnets {
        let magnets = shell::make_magnet_holes(spec);
        if !magnets.is_empty() {
            cutters.push(magnets);
        }
    }

    let floor_z = shell::GF_BASE_HEIGHT;
    let max_depth = wall_top_z - floor_z - 2.0;
    for p in pockets {
        if let Some(c) = pocket::pocket_cutter(p, spec, wall_top_z, max_depth, outer_w, outer_h) {
            cutters.push(c);
        }
    }

    // finger holes: the legacy cuts them on the polygon that carries them, at the hole's own
    // depth else the placement's else the bin's cutout depth. They share the pocket's frame:
    // a hole at (x, y) of a pocket outline is at the same layout (x, y).
    let to_solid = |p: Point| layout_to_solid(p, outer_w, outer_h);
    let _ = &to_solid;
    for p in pockets {
        if p.finger_holes.is_empty() {
            continue;
        }
        // the hole coordinates are relative to the pocket's own placement: the pocket outline
        // is already in the layout frame, and so are the holes
        if let Some(c) = holes::make_finger_holes(
            &p.finger_holes,
            wall_top_z,
            max_depth,
            spec.cutout_depth,
            p.depth_override,
            &|pt| layout_to_solid(pt, outer_w, outer_h),
        ) {
            cutters.push(c);
        }
    }

    // finger channels: bin-level scoops that join several pockets. They belong to the bin,
    // not to a tool, so they cut whether or not the bin holds tools, at the bin's cutout
    // depth (or their own override), and are clipped to the interior so they never breach
    // the wall.
    if !spec.channels.is_empty() {
        let clip = pocket::interior_rect(spec);
        if let Some(c) = holes::make_finger_holes(
            &spec.channels,
            wall_top_z,
            max_depth,
            spec.cutout_depth,
            None,
            &|pt| layout_to_solid(pt, outer_w, outer_h),
        ) && let Some(clipped) = chamfer::clip_to_interior(c, &clip, wall_top_z, max_depth)
        {
            cutters.push(clipped);
        }
    }

    // top-edge chamfers: a tapered bevel around every pocket and finger hole. The bevel's
    // floor is the pocket's own depth, or its shallowest band when it is profiled.
    if spec.cutout_chamfer > 0.0 {
        for p in pockets {
            let floor_depth = match pocket::profile_bands(p, spec, max_depth, outer_w, outer_h) {
                Some(bands) => bands
                    .iter()
                    .map(|b| b.depth_mm)
                    .fold(f64::INFINITY, f64::min),
                None => sporvaerk_core::resolve_pocket_depth(
                    p.depth_override,
                    None,
                    spec.cutout_depth,
                    max_depth,
                ),
            };
            if let Some(c) = chamfer::pocket_chamfer(
                p,
                spec,
                spec.cutout_chamfer,
                floor_depth,
                wall_top_z,
                outer_w,
                outer_h,
            ) {
                cutters.push(c);
            }
            if let Some(c) = chamfer::finger_hole_chamfers(
                &p.finger_holes,
                p.depth_override,
                spec.cutout_depth,
                spec.cutout_chamfer,
                max_depth,
                wall_top_z,
                &|pt| layout_to_solid(pt, outer_w, outer_h),
            ) {
                cutters.push(c);
            }
        }
        // a channel's top edge is bevelled like the finger holes around it, and its bevel
        // stops at the bin interior too
        if !spec.channels.is_empty() {
            let clip = pocket::interior_rect(spec);
            if let Some(c) = chamfer::finger_hole_chamfers(
                &spec.channels,
                None,
                spec.cutout_depth,
                spec.cutout_chamfer,
                max_depth,
                wall_top_z,
                &|pt| layout_to_solid(pt, outer_w, outer_h),
            ) && let Some(clipped) = chamfer::clip_to_interior(c, &clip, wall_top_z, max_depth)
            {
                cutters.push(clipped);
            }
        }
    }

    if !cutters.is_empty() {
        let all = Manifold::batch_boolean(&cutters, manifold_rust::types::OpType::Add);
        body = body.difference(&all);
    }

    let solid = body.translate(Vec3::new(0.0, 0.0, 0.0));
    match format!("{:?}", solid.status()).as_str() {
        "NoError" => Ok(Bin { solid }),
        other => Err(GeomError::NotManifold(other.to_string())),
    }
}

/// Convert a layout-frame point (origin top-left, y down) to the solid's frame (centred, y up).
pub fn layout_to_solid(p: Point, outer_w: f64, outer_h: f64) -> Point {
    Point {
        x: p.x - outer_w / 2.0 - 0.25,
        y: -(p.y - outer_h / 2.0 - 0.25),
    }
}

/// Parity tests: the legacy Python generator (tracefinity 0.12.0 + patches) was run on the
/// same bin specs and its volumes recorded in the change's evidence. The Rust port must
/// reproduce them: same shell, same lip, same magnets, same pocket cuts, same depth bands.
#[cfg(test)]
mod tests {
    use super::*;
    use sporvaerk_core::Point;

    fn rect_pocket(cx: f64, cy: f64, w: f64, h: f64) -> Pocket {
        Pocket {
            points: vec![
                Point {
                    x: cx - w / 2.0,
                    y: cy - h / 2.0,
                },
                Point {
                    x: cx + w / 2.0,
                    y: cy - h / 2.0,
                },
                Point {
                    x: cx + w / 2.0,
                    y: cy + h / 2.0,
                },
                Point {
                    x: cx - w / 2.0,
                    y: cy + h / 2.0,
                },
            ],
            holes: vec![],
            depth_override: None,
            profile: None,
            finger_holes: vec![],
        }
    }

    fn assert_close(actual: f64, expected: f64, tol: f64, what: &str) {
        assert!(
            (actual - expected).abs() <= tol,
            "{what}: got {actual:.4}, expected {expected:.4} (tol {tol})"
        );
    }

    #[test]
    fn the_shell_matches_the_legacy_generator() {
        let spec = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[]).unwrap();
        assert_eq!(bin.status(), "NoError");
        assert_close(bin.volume(), 93826.2506, 0.01, "shell volume");
        assert_eq!(bin.num_tri(), 1204, "shell triangle count");
        let b = bin.bounds();
        assert_close(b[0], -41.75, 1e-6, "min x");
        assert_close(b[3], 41.75, 1e-6, "max x");
        assert_close(b[4], 20.75, 1e-6, "max y");
        assert_close(b[5], 28.0, 1e-6, "max z");
        assert!(bin.is_watertight(), "the shell is watertight");
    }

    #[test]
    fn the_lip_and_magnets_match_the_legacy_generator() {
        let spec = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[]).unwrap();
        // the legacy generator's lip+magnets volume, matched exactly (no pocket to bias it)
        assert_close(bin.volume(), 94933.3414, 0.01, "lip+magnets volume");
        let b = bin.bounds();
        assert_close(b[5], 32.4, 1e-6, "lip top z");
        assert!(bin.is_watertight());
    }

    #[test]
    fn a_flat_pocket_matches_the_legacy_generator() {
        let spec = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        // the pocket at layout (42, 21), 40 × 20 mm, the bin's own frame (84 × 42).
        // The legacy generator reported 77826.2938: its CrossSection area is float32-biased
        // (923.99784 for an exact 924 rectangle, 0.0432 mm3 low at 20 mm), so the ideal —
        // the exact shell minus the exact 16000 mm3 prism — is the oracle.
        let bin = build_bin(&spec, &[rect_pocket(42.0, 21.0, 40.0, 20.0)]).unwrap();
        assert_close(
            bin.volume(),
            93826.250598 - 40.0 * 20.0 * 20.0,
            1e-4,
            "flat pocket volume",
        );
        assert!(bin.is_watertight());
    }

    #[test]
    fn a_depth_override_matches_the_legacy_generator() {
        let spec = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let mut pocket = rect_pocket(42.0, 21.0, 40.0, 20.0);
        pocket.depth_override = Some(10.0);
        let bin = build_bin(&spec, &[pocket]).unwrap();
        // exact: shell minus 40 x 20 x 10 (the legacy number 85826.2722 is 0.0216 low)
        assert_close(
            bin.volume(),
            93826.250598 - 40.0 * 20.0 * 10.0,
            1e-4,
            "override pocket volume",
        );
        assert!(bin.is_watertight());
    }

    #[test]
    fn a_profiled_pocket_matches_the_legacy_generator() {
        let spec = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let mut pocket = rect_pocket(42.0, 21.0, 40.0, 20.0);
        pocket.profile = Some(DepthProfile {
            axis_deg: 0.0,
            t_max: 20.0,
            step_mm: 0.1,
            stations: vec![
                ProfileStation {
                    f: 0.0,
                    thickness_mm: 20.0,
                },
                ProfileStation {
                    f: 1.0,
                    thickness_mm: 8.0,
                },
            ],
        });
        let bin = build_bin(&spec, &[pocket]).unwrap();
        // exact: depth(u) = (t_max + t(u)) / 2, so a 20 -> 8 mm profile over the 40 mm
        // outline runs depth 20 -> 14, mean 17 mm, cut 40 x 20 x 17 = 13600. The legacy
        // number 80226.2873 is float32-biased the same way as the flat pockets.
        assert_close(
            bin.volume(),
            93826.250598 - 40.0 * 20.0 * 17.0,
            1e-4,
            "profiled pocket volume",
        );
        assert!(bin.is_watertight());
    }

    #[test]
    fn the_binary_stl_is_well_formed_and_closed() {
        let spec = BinSpec {
            grid_x: 1.0,
            grid_y: 1.0,
            height_units: 3.0,
            magnets: false,
            stacking_lip: false,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[]).unwrap();
        let bytes = bin.stl().unwrap();
        assert!(bytes.len() > 84);
        let tri_count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        assert_eq!(tri_count, bin.num_tri());
        assert_eq!(bytes.len(), 84 + tri_count * 50, "binary STL size");
        assert_eq!(&bytes[..9], b"sporvaerk", "header names the writer");
    }
}

#[cfg(test)]
mod bridge_tests {
    use super::*;
    use sporvaerk_core::{Point, ThicknessStation};

    fn rect(w: f64, h: f64) -> Vec<Point> {
        vec![
            Point {
                x: -w / 2.0,
                y: -h / 2.0,
            },
            Point {
                x: w / 2.0,
                y: -h / 2.0,
            },
            Point {
                x: w / 2.0,
                y: h / 2.0,
            },
            Point {
                x: -w / 2.0,
                y: h / 2.0,
            },
        ]
    }

    #[test]
    fn a_tool_outline_centred_in_the_bin_grows_by_its_clearance() {
        let outline = rect(40.0, 20.0);
        let tool = ToolPocket {
            outline: &outline,
            holes: &[],
            clearance: 1.0,
            depth_override: None,
            profile: None,
            finger_holes: &[],
            smoothed: false,
            smooth_level: 0.5,
        };
        let pocket = pocket_for_tool(&tool, 2.0, 1.0).unwrap();
        assert_eq!(pocket.points.len(), 4);
        let xs: Vec<f64> = pocket.points.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = pocket.points.iter().map(|p| p.y).collect();
        let (min_x, max_x) = (
            xs.iter().cloned().fold(f64::INFINITY, f64::min),
            xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        let (min_y, max_y) = (
            ys.iter().cloned().fold(f64::INFINITY, f64::min),
            ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        // centred in 84 x 42 at (42, 21), grown by 1 mm each side: 42 x 22
        assert!((min_x - 21.0).abs() < 1e-6, "min x {min_x}");
        assert!((max_x - 63.0).abs() < 1e-6, "max x {max_x}");
        assert!((min_y - 10.0).abs() < 1e-6, "min y {min_y}");
        assert!((max_y - 32.0).abs() < 1e-6, "max y {max_y}");
    }

    #[test]
    fn the_bridged_bin_matches_the_legacy_generator_with_clearance() {
        // legacy reference: 40 x 20 tool at clearance 1 in a 2x1x4 bin, magnets off, lip off
        let outline = rect(40.0, 20.0);
        let tool = ToolPocket {
            outline: &outline,
            holes: &[],
            clearance: 1.0,
            depth_override: None,
            profile: None,
            finger_holes: &[],
            smoothed: false,
            smooth_level: 0.5,
        };
        let pocket = pocket_for_tool(&tool, 2.0, 1.0).unwrap();
        let spec = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[pocket]).unwrap();
        // 93826.2506 (the legacy shell, exact) - 42 x 22 x 20 (18480, exact) = 75346.2506.
        // The legacy generator reported 75346.2938 for this bin: its CrossSection area is
        // float32-biased (923.99784 for an exact 924 rectangle), so the ideal is the oracle.
        let ideal = 93826.2506 - 42.0 * 22.0 * 20.0;
        assert!(
            (bin.volume() - ideal).abs() < 0.01,
            "volume {} != {ideal}",
            bin.volume()
        );
        assert!(bin.is_watertight());
    }

    #[test]
    fn a_rectangular_pocket_removes_exactly_its_prism() {
        // The legacy Python generator's CrossSection reports an area of 923.99784 for an
        // exact 42 x 22 rectangle (float32 kernel noise), so its volume is 0.0432 mm3 low at
        // 20 mm depth — the same at every pocket size and proportional to depth. The Rust
        // kernel is exact, so the pocket cut must be exactly w * h * depth, not merely close
        // to the legacy number.
        let outline = rect(40.0, 20.0);
        let tool = ToolPocket {
            outline: &outline,
            holes: &[],
            clearance: 1.0,
            depth_override: None,
            profile: None,
            finger_holes: &[],
            smoothed: false,
            smooth_level: 0.5,
        };
        let pocket = pocket_for_tool(&tool, 2.0, 1.0).unwrap();
        let base = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let shell = build_bin(&base, &[]).unwrap();
        for (depth, ideal) in [(20.0, 18480.0), (10.0, 9240.0), (5.0, 4620.0)] {
            let mut p = pocket.clone();
            p.depth_override = Some(depth);
            let cut = shell.volume() - build_bin(&base, &[p]).unwrap().volume();
            assert!(
                (cut - ideal).abs() < 1e-6,
                "42 x 22 x {depth} cut was {cut:.6}, ideal {ideal}"
            );
        }
        // the same at a different footprint: 20 x 10 x 20
        let mut small = pocket;
        small.points = vec![
            Point { x: 21.0, y: 10.0 },
            Point { x: 41.0, y: 10.0 },
            Point { x: 41.0, y: 20.0 },
            Point { x: 21.0, y: 20.0 },
        ];
        let cut = shell.volume() - build_bin(&base, &[small]).unwrap().volume();
        assert!((cut - 4000.0).abs() < 1e-6, "20 x 10 x 20 cut was {cut:.6}");
    }

    #[test]
    fn a_smoothed_tool_produces_the_legacy_smoothed_bin() {
        // legacy `prepare_for_generation(smoothed=True, level=0.5)` on the 40 x 20 outline at
        // clearance 1: 16-point pocket with area 920.912799 mm2 (shoelace). In a 2x1x4 bin
        // with the defaults (lip + magnets) the legacy generator reported 76515.0886 mm3;
        // the exact answer is 94933.341432 - 920.912799 * 20 = 76515.085452, the 0.003
        // difference being the same float32 cross-section bias as the flat pockets.
        let outline = rect(40.0, 20.0);
        let tool = ToolPocket {
            outline: &outline,
            holes: &[],
            clearance: 1.0,
            depth_override: None,
            profile: None,
            finger_holes: &[],
            smoothed: true,
            smooth_level: 0.5,
        };
        let pocket = pocket_for_tool(&tool, 2.0, 1.0).unwrap();
        assert_eq!(
            pocket.points.len(),
            16,
            "the smoothed pocket keeps 16 points"
        );
        let area = shoelace(&pocket.points);
        assert!(
            (area - 920.9128).abs() < 0.01,
            "smoothed pocket area {area:.4} != 920.9128"
        );
        let spec = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[pocket]).unwrap();
        assert!(bin.is_watertight());
        let expected = 94933.341432 - area * 20.0;
        assert!(
            (bin.volume() - expected).abs() < 0.01,
            "bin {} != {expected}",
            bin.volume()
        );
        // and the smoothed pocket cuts less than the sharp one by the rounded corners
        assert!(bin.volume() > 94933.341432 - 42.0 * 22.0 * 20.0 - 1.0);
    }

    fn shoelace(pts: &[Point]) -> f64 {
        let mut sum = 0.0;
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            sum += a.x * b.y - b.x * a.y;
        }
        (sum / 2.0).abs()
    }

    #[test]
    fn a_profile_turns_into_fractions_for_the_generator() {
        let outline = rect(40.0, 20.0);
        let stations = vec![
            ThicknessStation {
                u: -20.0,
                thickness_mm: 20.0,
            },
            ThicknessStation {
                u: 20.0,
                thickness_mm: 8.0,
            },
        ];
        let tool = ToolPocket {
            outline: &outline,
            holes: &[],
            clearance: 1.0,
            depth_override: Some(20.0),
            finger_holes: &[],
            smoothed: false,
            smooth_level: 0.5,
            profile: Some(ToolProfile {
                axis_deg: 0.0,
                step_mm: 0.1,
                stations: &stations,
                rotation_deg: 0.0,
            }),
        };
        let pocket = pocket_for_tool(&tool, 2.0, 1.0).unwrap();
        let prof = pocket.profile.unwrap();
        assert_eq!(prof.t_max, 20.0);
        assert_eq!(prof.stations.len(), 2);
        assert_eq!(prof.stations[0].f, 0.0);
        assert_eq!(prof.stations[1].f, 1.0);
        assert_eq!(prof.axis_deg, 0.0);
    }
}

/// Finger-hole parity: the legacy generator on a 2x1x4 carrier (magnets off, lip off,
/// cutout depth 20) delivered these cut volumes against the 93826.250598 shell:
/// circle r10 4175.2661, cylinder r5 1570.1656, square half 5 2000.5, rectangle 12x8 1920.48,
/// stadium 24x10 4352.9143, rounded square 12 2774.1655, filleted rectangle 12x20 4658.1326.
#[cfg(test)]
mod hole_tests {
    use super::*;
    use crate::holes::resolve_depth;
    use crate::holes::{finger_hole_cutter, sphere_dish_depth, sphere_rim_radius};
    use crate::shell::{GF_BASE_HEIGHT, build_shell};
    use manifold_rust::manifold::Manifold;
    use sporvaerk_core::Point;

    fn spec() -> BinSpec {
        BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        }
    }

    /// The shell plus one finger hole cut, in the solid frame. The legacy oracle cut these on
    /// a carrier at the bin's centre (layout (42, 21) of an 84 x 42 bin).
    fn cut(hole: FingerHole) -> f64 {
        let sp = spec();
        let outer_w = sp.grid_x * shell::GF_GRID - 0.5;
        let outer_h = sp.grid_y * shell::GF_GRID - 0.5;
        let wall_top_z = sp.height_units * shell::GF_HEIGHT_UNIT;
        let max_depth = wall_top_z - GF_BASE_HEIGHT - 2.0;
        let body = build_shell(&sp);
        let depth = resolve_depth(hole.depth_override, None, sp.cutout_depth, max_depth);
        let to_solid = |p: Point| layout_to_solid(p, outer_w, outer_h);
        let cutter = finger_hole_cutter(&hole, depth, wall_top_z, &to_solid).unwrap();
        let cut = body.difference(&cutter);
        body.volume() - cut.volume()
    }

    fn at_centre(shape: FingerHoleShape, radius: f64) -> FingerHole {
        FingerHole {
            x: 42.0,
            y: 21.0,
            radius,
            shape,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
        }
    }

    #[test]
    fn a_ball_dish_is_capped_at_the_ball_diameter_less_the_rim_margin() {
        assert!((sphere_dish_depth(10.0, 20.0) - 19.5).abs() < 1e-12);
        // a shallow pocket uses the pocket depth itself
        assert!((sphere_dish_depth(10.0, 8.0) - 8.0).abs() < 1e-12);
        // a radius below the margin caps at 2r - r = r
        assert!((sphere_dish_depth(0.2, 20.0) - 0.2).abs() < 1e-12);
        // the rim radius is the opening at the surface
        let r = sphere_rim_radius(10.0, 19.5);
        assert!((r - 3.1225).abs() < 1e-3, "rim {r}");
    }

    #[test]
    fn the_ball_dish_matches_the_legacy_generator() {
        // the legacy generator's cut on the 2x1x4 carrier: a 10 mm ball dish reaches 19.5 mm
        // (capped at 2r - 0.5) and cuts exactly this volume, tessellation included
        let c = cut(at_centre(FingerHoleShape::Circle, 10.0));
        assert!((c - 4175.2661).abs() < 1e-3, "ball dish cut {c}");
    }

    #[test]
    fn a_cylinder_square_and_rectangle_match_the_legacy_generator() {
        let cyl = cut(at_centre(FingerHoleShape::Cylinder, 5.0));
        assert!((cyl - 1570.1656).abs() < 1e-3, "cylinder cut {cyl}");

        let sq = cut(at_centre(FingerHoleShape::Square, 5.0));
        // the cutter is depth + 0.01 tall, so a 10 x 10 x 20.01 cube cuts 2000.5
        assert!((sq - 2000.5).abs() < 1e-3, "square cut {sq}");

        let mut rect = at_centre(FingerHoleShape::Rectangle, 1.0);
        rect.width = Some(12.0);
        rect.height = Some(8.0);
        let r = cut(rect);
        // 12 x 8 x 20.01 = 1920.48
        assert!((r - 1920.48).abs() < 1e-3, "rectangle cut {r}");
    }

    #[test]
    fn a_stadium_and_a_rounded_square_match_the_legacy_generator() {
        let mut st = at_centre(FingerHoleShape::Stadium, 1.0);
        st.width = Some(24.0);
        st.height = Some(10.0);
        let s = cut(st);
        assert!((s - 4352.9143).abs() < 1e-3, "stadium cut {s}");

        let mut rs = at_centre(FingerHoleShape::RoundedSquare, 1.0);
        rs.width = Some(12.0);
        rs.height = Some(12.0);
        let q = cut(rs);
        assert!((q - 2774.1655).abs() < 1e-3, "rounded square cut {q}");
    }

    #[test]
    fn a_filleted_rectangle_matches_the_legacy_generator() {
        let mut fr = at_centre(FingerHoleShape::FilletedRectangle, 1.0);
        fr.width = Some(12.0);
        fr.height = Some(20.0);
        let f = cut(fr);
        assert!((f - 4658.1326).abs() < 1e-3, "filleted rectangle cut {f}");
    }

    #[test]
    fn a_hole_depth_override_wins_over_the_placement_and_the_bin() {
        let max_depth = 28.0 - GF_BASE_HEIGHT - 2.0;
        assert_eq!(resolve_depth(Some(12.0), Some(9.0), 20.0, max_depth), 12.0);
        assert_eq!(resolve_depth(None, Some(9.0), 20.0, max_depth), 9.0);
        assert_eq!(resolve_depth(None, None, 20.0, max_depth), 20.0);
        // the 5 mm floor and the physical cap
        assert_eq!(resolve_depth(Some(1.0), None, 20.0, max_depth), 5.0);
        assert_eq!(resolve_depth(Some(99.0), None, 20.0, 10.0), 10.0);
    }

    #[test]
    fn a_hole_cuts_the_shell_through_its_own_pocket() {
        // a pocket with a finger hole riding on it: the hole is cut too
        let mut pocket = Pocket {
            points: vec![
                Point { x: 22.0, y: 11.0 },
                Point { x: 62.0, y: 11.0 },
                Point { x: 62.0, y: 31.0 },
                Point { x: 22.0, y: 31.0 },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            // beside the pocket, not inside it: a hole in already-removed space cuts nothing
            finger_holes: vec![FingerHole {
                x: 42.0,
                y: 4.0,
                radius: 6.0,
                shape: FingerHoleShape::Circle,
                width: None,
                height: None,
                rotation: 0.0,
                corner_radius: None,
                depth_override: None,
            }],
        };
        let sp = spec();
        let with = build_bin(&sp, &[pocket.clone()]).unwrap();
        pocket.finger_holes.clear();
        let without = build_bin(&sp, &[pocket]).unwrap();
        assert!(
            with.volume() < without.volume(),
            "the finger hole cut nothing: {} vs {}",
            with.volume(),
            without.volume()
        );
        assert!(with.is_watertight());
    }

    #[test]
    fn all_seven_shapes_build_a_valid_manifold() {
        for (shape, radius) in [
            (FingerHoleShape::Circle, 10.0),
            (FingerHoleShape::Cylinder, 5.0),
            (FingerHoleShape::Square, 5.0),
            (FingerHoleShape::Rectangle, 1.0),
            (FingerHoleShape::FilletedRectangle, 1.0),
            (FingerHoleShape::Stadium, 1.0),
            (FingerHoleShape::RoundedSquare, 1.0),
        ] {
            let mut h = at_centre(shape, radius);
            if matches!(
                shape,
                FingerHoleShape::Rectangle
                    | FingerHoleShape::FilletedRectangle
                    | FingerHoleShape::Stadium
                    | FingerHoleShape::RoundedSquare
            ) {
                h.width = Some(12.0);
                h.height = Some(12.0);
            }
            let sp = spec();
            let outer_w = sp.grid_x * shell::GF_GRID - 0.5;
            let outer_h = sp.grid_y * shell::GF_GRID - 0.5;
            let wall_top_z = sp.height_units * shell::GF_HEIGHT_UNIT;
            let max_depth = wall_top_z - GF_BASE_HEIGHT - 2.0;
            let depth = resolve_depth(None, None, sp.cutout_depth, max_depth);
            let cutter = finger_hole_cutter(&h, depth, wall_top_z, &|p: Point| {
                layout_to_solid(p, outer_w, outer_h)
            });
            let cutter: Manifold = cutter.unwrap_or_else(|| panic!("no cutter for {shape:?}"));
            assert!(!cutter.is_empty(), "{shape:?} cutter is empty");
            assert!(
                format!("{:?}", cutter.status()) == "NoError",
                "{shape:?} is not a manifold"
            );
        }
    }
}

/// Chamfer parity: the legacy generator on a 2x1x4 bin (magnets off, lip off, cutout depth
/// 20) with a 42x24 pocket centred at layout (21..63, 10..32), shell 93826.250598, pocket
/// alone 75346.250598. A chamfer of 0.5 / 0.8 / 1.0 / 2.0 / 5.0 cut volumes 75330.4473 /
/// 75305.1736 / 75281.6205 / 75081.0072 / 73583.4895 (the legacy float32 pocket baseline is
/// 75346.293778, so every value here is the legacy one minus the 0.04318 bias).
#[cfg(test)]
mod chamfer_tests {
    use super::*;

    fn spec(chamfer: f64) -> BinSpec {
        BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            cutout_chamfer: chamfer,
            ..BinSpec::default()
        }
    }

    fn pocket() -> Pocket {
        Pocket {
            points: vec![
                Point { x: 21.0, y: 10.0 },
                Point { x: 63.0, y: 10.0 },
                Point { x: 63.0, y: 32.0 },
                Point { x: 21.0, y: 32.0 },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            finger_holes: Vec::new(),
        }
    }

    #[test]
    fn the_chamfer_width_is_clamped_to_the_pocket_floor() {
        assert_eq!(effective_chamfer(0.8, 20.0), 0.8);
        // a 1.6 mm pocket keeps 0.6 mm of bevel: clamped to depth - 1
        assert!((effective_chamfer(2.0, 1.6) - 0.6).abs() < 1e-12);
        // a pocket no deeper than 1 mm gets no bevel at all
        assert_eq!(effective_chamfer(2.0, 1.0), 0.0);
    }

    #[test]
    fn a_pocket_chamfer_matches_the_legacy_generator() {
        // the bevel's own volume: the legacy pocket alone was 75346.293778 (its float32
        // baseline, 0.043178 above the exact 75346.250598), and each bevel cut it by
        // 15.8464 / 41.1201 / 64.6732 / 265.2865 / 1762.8043 mm3. The increment cancels the
        // baseline bias, so the port must match it to 1e-3.
        let base = build_bin(&spec(0.0), &[pocket()]).unwrap().volume();
        assert!((base - 75346.250598).abs() < 1e-5, "pocket baseline {base}");
        let cases: [(f64, f64); 5] = [
            (0.5, 15.846432),
            (0.8, 41.120139),
            (1.0, 64.673246),
            (2.0, 265.286543),
            (5.0, 1762.804263),
        ];
        for (chamfer, cut) in cases {
            let b = build_bin(&spec(chamfer), &[pocket()]).unwrap();
            let bevel = base - b.volume();
            // the legacy bevel at 5 mm carries 0.0041 mm3 of its own float32 round-join
            // error (2.3e-6 relative); every smaller bevel matches to 1e-3 absolute
            let tol = (cut * 1e-5).max(1e-3);
            assert!(
                (bevel - cut).abs() < tol,
                "chamfer {chamfer}: bevel {bevel} mm3, expected {cut} (tol {tol})"
            );
            assert!(b.is_watertight(), "chamfer {chamfer} is not watertight");
        }
    }

    #[test]
    fn a_deep_chamfer_is_clamped_to_the_pocket_floor() {
        // a 20 mm pocket with a 30 mm chamfer request: clamped to 19 mm, not 30. The bevel
        // must leave a floor: the bin is still a valid solid and its volume is the 19 mm
        // bevel's, not the 30 mm one's.
        let clamped = build_bin(&spec(19.0), &[pocket()]).unwrap();
        let over = build_bin(&spec(30.0), &[pocket()]).unwrap();
        assert!((clamped.volume() - over.volume()).abs() < 1e-6);
        assert_eq!(over.status(), "NoError");
        assert!(over.is_watertight());
    }

    #[test]
    fn a_chamfer_without_a_pocket_cuts_nothing_extra() {
        // no pockets: the bevel has nothing to run around, so the bins match the shell
        let plain = build_bin(&spec(0.0), &[]).unwrap().volume();
        let bevel = build_bin(&spec(2.0), &[]).unwrap().volume();
        assert!((plain - bevel).abs() < 1e-9, "plain {plain} bevel {bevel}");
    }

    #[test]
    fn a_finger_hole_is_chamfered_too() {
        // a radius-3 drill beside the pocket, layout (42, 8). The legacy cut the hole to
        // 74842.923325 and its chamfer to 74799.135007 at 0.8 and 74562.504721 at 2.0 —
        // bevels of 43.788318 and 280.418604 mm3, which cancel the float32 pocket baseline
        let mut p = pocket();
        p.finger_holes = vec![FingerHole {
            x: 42.0,
            y: 8.0,
            radius: 3.0,
            shape: FingerHoleShape::Cylinder,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
        }];
        let base = build_bin(&spec(0.0), &[p.clone()]).unwrap().volume();
        assert!((base - 74842.880147).abs() < 1e-3, "hole baseline {base}");
        for (chamfer, cut) in [(0.8, 43.788318), (2.0, 280.418604)] {
            let b = build_bin(&spec(chamfer), &[p.clone()]).unwrap();
            let bevel = base - b.volume();
            assert!(
                (bevel - cut).abs() < 1e-3,
                "hole chamfer {chamfer}: bevel {bevel} mm3, expected {cut}"
            );
            assert!(
                b.is_watertight(),
                "hole chamfer {chamfer} is not watertight"
            );
        }
    }

    #[test]
    fn a_ball_dish_chamfer_ring_sits_on_the_dish_rim() {
        // a radius-6 ball dish at depth 20 reaches 19.5 mm; its rim radius is 4.90 mm, and
        // the legacy chamfer ring is built on that rim, not the 6 mm equator. The legacy
        // dish cut the bin to 74681.416540 and its 0.8 chamfer to 74640.569277: a bevel of
        // 40.847263 mm3
        let mut p = pocket();
        p.finger_holes = vec![FingerHole {
            x: 42.0,
            y: 8.0,
            radius: 6.0,
            shape: FingerHoleShape::Circle,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
        }];
        let base = build_bin(&spec(0.0), &[p.clone()]).unwrap().volume();
        let bevel = base - build_bin(&spec(0.8), &[p.clone()]).unwrap().volume();
        assert!(bevel > 0.0, "the dish chamfer cut nothing");
        assert!(
            (bevel - 40.847263).abs() < 1e-3,
            "dish chamfer bevel {bevel} mm3, expected 40.847263"
        );
    }

    #[test]
    fn chamfered_bins_stay_valid_manifolds() {
        for chamfer in [0.0, 0.8, 2.0, 5.0] {
            let b = build_bin(&spec(chamfer), &[pocket()]).unwrap();
            assert_eq!(b.status(), "NoError", "chamfer {chamfer}");
            assert!(b.is_watertight(), "chamfer {chamfer}");
            assert!(!b.stl().unwrap().is_empty());
        }
    }
}

/// Finger-channel parity: the legacy generator on a 2x1x4 bin (magnets off, lip off, cutout
/// depth 20; shell 93826.250598) cut bin-level channels (bin-space mm) to 92256.085027
/// (cylinder r5 at the centre), 93011.178864 (cylinder r5 at x=2, clipped to the interior),
/// 89473.336336 (stadium 24x10), 91905.770606 (rectangle 12x8), 92245.640536 (r5 with a 0.8
/// bevel) and 92927.286859 (ball dish r6). Each matches the finger-hole cut of the same shape;
/// the difference is only the clip to the bin interior.
#[cfg(test)]
mod channel_tests {
    use super::*;

    fn spec(channels: Vec<FingerHole>) -> BinSpec {
        BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            channels,
            ..BinSpec::default()
        }
    }

    fn channel(shape: FingerHoleShape, radius: f64) -> FingerHole {
        FingerHole {
            x: 42.0,
            y: 21.0,
            radius,
            shape,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
        }
    }

    #[test]
    fn a_channel_is_cut_even_with_no_pockets() {
        // a channel belongs to the bin: it cuts with no tools in it
        let plain = build_bin(&spec(vec![]), &[]).unwrap().volume();
        let with = build_bin(&spec(vec![channel(FingerHoleShape::Cylinder, 5.0)]), &[])
            .unwrap()
            .volume();
        assert!(
            (with - 92256.085027).abs() < 1e-3,
            "channel bin {with} expected 92256.085027"
        );
        assert!((plain - 93826.250598).abs() < 1e-5);
    }

    #[test]
    fn the_channel_shapes_match_the_legacy_generator() {
        for (shape, radius, w, h, expected) in [
            (FingerHoleShape::Cylinder, 5.0, None, None, 92256.085027),
            (
                FingerHoleShape::Stadium,
                1.0,
                Some(24.0),
                Some(10.0),
                89473.336336,
            ),
            (
                FingerHoleShape::Rectangle,
                1.0,
                Some(12.0),
                Some(8.0),
                91905.770606,
            ),
            (FingerHoleShape::Circle, 6.0, None, None, 92927.286859),
        ] {
            let mut c = channel(shape, radius);
            c.width = w;
            c.height = h;
            let b = build_bin(&spec(vec![c]), &[]).unwrap();
            assert!(
                (b.volume() - expected).abs() < 1e-3,
                "{shape:?}: volume {} expected {expected}",
                b.volume()
            );
            assert!(b.is_watertight(), "{shape:?} is not watertight");
        }
    }

    #[test]
    fn a_channel_never_breaches_the_wall() {
        // a channel at x = 2 sits in the wall margin: the legacy clipped it to the interior
        // and the bin stayed at 93011.178864, larger than an unclipped hole would be
        let mut c = channel(FingerHoleShape::Cylinder, 5.0);
        c.x = 2.0;
        let b = build_bin(&spec(vec![c]), &[]).unwrap();
        assert!(
            (b.volume() - 93011.178864).abs() < 1e-3,
            "wall channel volume {} expected 93011.178864",
            b.volume()
        );
        assert!(b.is_watertight());
    }

    #[test]
    fn a_channel_is_bevelled_and_clipped_too() {
        // a radius-5 cylinder channel with a 0.8 bevel: the legacy cut it to 92245.640536
        let b = build_bin(
            &BinSpec {
                cutout_chamfer: 0.8,
                ..spec(vec![channel(FingerHoleShape::Cylinder, 5.0)])
            },
            &[],
        )
        .unwrap();
        assert!(
            (b.volume() - 92245.640536).abs() < 1e-2,
            "bevelled channel volume {} expected 92245.640536",
            b.volume()
        );
        assert!(b.is_watertight());
    }

    #[test]
    fn a_channel_cuts_alongside_a_pocket() {
        // a channel and a pocket in the same bin both cut, and the bin stays valid
        let pocket = Pocket {
            points: vec![
                Point { x: 21.0, y: 10.0 },
                Point { x: 63.0, y: 10.0 },
                Point { x: 63.0, y: 32.0 },
                Point { x: 21.0, y: 32.0 },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            finger_holes: Vec::new(),
        };
        let mut c = channel(FingerHoleShape::Cylinder, 4.0);
        c.y = 6.0;
        let b = build_bin(&spec(vec![c]), std::slice::from_ref(&pocket)).unwrap();
        let pocket_only = build_bin(&spec(vec![]), &[pocket]).unwrap();
        assert!(b.volume() < pocket_only.volume());
        assert_eq!(b.status(), "NoError");
        assert!(b.is_watertight());
    }

    #[test]
    fn channels_stay_valid_manifolds() {
        for shape in [
            FingerHoleShape::Circle,
            FingerHoleShape::Cylinder,
            FingerHoleShape::Square,
            FingerHoleShape::Rectangle,
            FingerHoleShape::FilletedRectangle,
            FingerHoleShape::Stadium,
            FingerHoleShape::RoundedSquare,
        ] {
            let mut c = channel(shape, 1.0);
            if !matches!(
                shape,
                FingerHoleShape::Circle | FingerHoleShape::Cylinder | FingerHoleShape::Square
            ) {
                c.width = Some(12.0);
                c.height = Some(12.0);
            }
            let b = build_bin(&spec(vec![c]), &[]).unwrap();
            assert_eq!(b.status(), "NoError", "{shape:?}");
            assert!(b.is_watertight(), "{shape:?}");
        }
    }
}
