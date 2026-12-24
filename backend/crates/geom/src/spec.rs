//! The bin spec and the pocket description: plain data, serde-serialisable so the API and the
//! store can carry them.

use serde::{Deserialize, Serialize};
use sporvaerk_core::Point;

/// The Gridfinity bin parameters this generator honours. Defaults match the legacy generator.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BinSpec {
    pub grid_x: f64,
    pub grid_y: f64,
    pub height_units: f64,
    #[serde(default = "default_true")]
    pub magnets: bool,
    #[serde(default = "default_magnet_diameter")]
    pub magnet_diameter: f64,
    #[serde(default = "default_magnet_depth")]
    pub magnet_depth: f64,
    #[serde(default = "default_true")]
    pub stacking_lip: bool,
    #[serde(default = "default_wall")]
    pub wall_thickness: f64,
    #[serde(default = "default_cutout_depth")]
    pub cutout_depth: f64,
}

fn default_true() -> bool {
    true
}
fn default_magnet_diameter() -> f64 {
    6.0
}
fn default_magnet_depth() -> f64 {
    2.4
}
fn default_wall() -> f64 {
    1.6
}
fn default_cutout_depth() -> f64 {
    20.0
}

impl Default for BinSpec {
    fn default() -> Self {
        Self {
            grid_x: 2.0,
            grid_y: 2.0,
            height_units: 4.0,
            magnets: true,
            magnet_diameter: 6.0,
            magnet_depth: 2.4,
            stacking_lip: true,
            wall_thickness: 1.6,
            cutout_depth: 20.0,
        }
    }
}

/// One station of a depth profile in the generator's frame: `f` is a fraction of the
/// outline's extent along the axis, `thickness_mm` the measured thickness there.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ProfileStation {
    pub f: f64,
    pub thickness_mm: f64,
}

/// The profile a placement carries into the generator: the axis already turned by the
/// placement rotation, stations as fractions.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DepthProfile {
    pub axis_deg: f64,
    pub t_max: f64,
    pub step_mm: f64,
    pub stations: Vec<ProfileStation>,
}

/// A pocket to cut: an outline (layout frame, mm from the bin's top-left), optional holes,
/// an optional depth override and an optional depth profile.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pocket {
    pub points: Vec<Point>,
    #[serde(default)]
    pub holes: Vec<Vec<Point>>,
    #[serde(default)]
    pub depth_override: Option<f64>,
    #[serde(default)]
    pub profile: Option<DepthProfile>,
}
