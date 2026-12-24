//! Domain types and the pure rules the rest of the backend is built from.
//!
//! Nothing here does I/O or knows about HTTP, sqlite or a file format. It holds the rules that
//! must have exactly one implementation: the pocket depth, its floor and its clamps.

use serde::{Deserialize, Serialize};

/// A point in millimetres, in whatever frame its owner defines.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// One measured station of a tool's thickness profile: the thickness at `u` mm along the
/// profile axis, in the tool's own frame.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThicknessStation {
    pub u: f64,
    pub thickness_mm: f64,
}

/// The pocket depth rule: the thickest station sits flush with the top face, so the floor
/// sits at its radius there and rises under the thinner stations.
///
/// `depth(u) = (t_max + t(u)) / 2`, never deeper than the tool is thick.
pub fn depth_at(thickness_mm: f64, t_max: f64) -> f64 {
    (t_max + thickness_mm.min(t_max)) / 2.0
}

/// Round a pocket depth up to the next multiple of `step` (0.1 mm for a printer, 1-2 mm for a
/// foam knife's passes). A step of zero leaves the value unchanged.
pub fn quantise_depth_up(value: f64, step: f64) -> f64 {
    if step <= 0.0 {
        return value;
    }
    (value / step).ceil() * step
}

/// The pocket depth for one station of a profile at a step.
pub fn station_depth(station: &ThicknessStation, t_max: f64, step: f64) -> f64 {
    quantise_depth_up(depth_at(station.thickness_mm, t_max), step)
}

/// The pocket depth clamp: `min(max_depth, max(5, value))`.
pub fn clamp_pocket_depth(value: f64, max_depth: f64) -> f64 {
    max_depth.min(5.0_f64.max(value))
}

/// The depth a placed tool inherits with no override: its measured thickness, else the bin's
/// cutout depth, clamped like the generator.
pub fn resolve_pocket_depth(
    depth_override: Option<f64>,
    thickness_mm: Option<f64>,
    cutout_depth: f64,
    max_depth: f64,
) -> f64 {
    let base = depth_override.or(thickness_mm).unwrap_or(cutout_depth);
    clamp_pocket_depth(base, max_depth)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_depth_rule_is_half_the_max_plus_the_station() {
        // A 33 mm handle and a 13 mm bit holder: the handle sits flush at 33 mm, the bit
        // holder gets a 23 mm floor.
        assert_eq!(depth_at(33.0, 33.0), 33.0);
        assert_eq!(depth_at(13.0, 33.0), 23.0);
    }

    #[test]
    fn the_depth_rule_never_claims_a_tool_thicker_than_it_is() {
        assert_eq!(depth_at(40.0, 33.0), 33.0);
    }

    #[test]
    fn depths_round_up_to_the_step() {
        assert_eq!(quantise_depth_up(23.0, 0.1), 23.0);
        assert_eq!(quantise_depth_up(23.0, 2.0), 24.0);
        assert_eq!(quantise_depth_up(16.5, 2.0), 18.0);
        assert_eq!(quantise_depth_up(16.5, 0.0), 16.5);
    }

    #[test]
    fn the_step_is_the_knob_for_foam_and_printing() {
        let handle = ThicknessStation {
            u: 0.0,
            thickness_mm: 33.0,
        };
        let chuck = ThicknessStation {
            u: 100.0,
            thickness_mm: 13.0,
        };
        assert_eq!(station_depth(&handle, 33.0, 0.1), 33.0);
        assert_eq!(station_depth(&chuck, 33.0, 0.1), 23.0);
        assert_eq!(station_depth(&handle, 33.0, 2.0), 34.0);
        assert_eq!(station_depth(&chuck, 33.0, 2.0), 24.0);
    }

    #[test]
    fn the_pocket_floor_is_five_millimetres_and_the_bin_maximum_clamps() {
        assert_eq!(clamp_pocket_depth(2.0, 21.0), 5.0);
        assert_eq!(clamp_pocket_depth(30.0, 21.0), 21.0);
        assert_eq!(clamp_pocket_depth(12.0, 21.0), 12.0);
    }

    #[test]
    fn an_override_wins_over_the_measured_thickness_and_the_bin_default() {
        assert_eq!(
            resolve_pocket_depth(Some(12.0), Some(9.5), 20.0, 21.0),
            12.0
        );
        assert_eq!(resolve_pocket_depth(None, Some(9.5), 20.0, 21.0), 9.5);
        assert_eq!(resolve_pocket_depth(None, None, 20.0, 21.0), 20.0);
    }
}
