//! Solid modelling: the Gridfinity bin shell, its stacking lip, magnet holes and the cut
//! pockets, as manifolds. The rules (pocket depth, depth bands) come from `sporvaerk-core`;
//! this crate turns a bin spec and a list of pockets into a watertight solid and an STL.

use manifold_rust::linalg::Vec3;
use manifold_rust::manifold::Manifold;
use sporvaerk_core::Point;
use stl::Watertight;

pub mod pocket;
pub mod shell;
pub mod spec;
pub mod stl;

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
        assert_close(bin.volume(), 94933.3414, 0.05, "lip+magnets volume");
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
        // the pocket at layout (42, 21), 40 × 20 mm, the bin's own frame (84 × 42)
        let bin = build_bin(&spec, &[rect_pocket(42.0, 21.0, 40.0, 20.0)]).unwrap();
        assert_close(bin.volume(), 77826.2938, 0.05, "flat pocket volume");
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
        assert_close(bin.volume(), 85826.2722, 0.05, "override pocket volume");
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
        assert_close(bin.volume(), 80226.2873, 0.05, "profiled pocket volume");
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
