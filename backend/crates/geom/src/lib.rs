//! Solid modelling: the Gridfinity bin shell, its stacking lip, magnet holes and the cut
//! pockets, as manifolds. The rules (pocket depth, depth bands) come from `sporvaerk-core`;
//! this crate turns a bin spec and a list of pockets into a watertight solid and an STL.

use manifold_rust::linalg::Vec3;
use manifold_rust::manifold::Manifold;
use sporvaerk_core::Point;
use stl::Watertight;

pub mod bridge;
pub mod nest;
pub mod pocket;
pub mod shell;
pub mod smooth;
pub mod spec;
pub mod stl;

pub use bridge::{ToolPocket, ToolProfile, pocket_for_tool};
pub use nest::{NestLayout, NestResult, NestTool, nest_placed_tools};
pub use smooth::{prepare_outline, simplify_outline, smooth_ring};
pub use spec::{BinSpec, DepthProfile, Pocket, ProfileStation};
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
