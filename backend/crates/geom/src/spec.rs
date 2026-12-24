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
    /// The top-edge chamfer width in millimetres (0 = no bevel), clamped per feature to
    /// `pocket_depth - 1` so a shallow cutout keeps a floor under its bevel.
    #[serde(default)]
    pub cutout_chamfer: f64,
    /// Bin-level finger channels: scoops that join several pockets, in bin-space millimetres
    /// (the same frame as the bin's layout). They belong to the bin, not to a tool, so they
    /// are cut whether or not the bin holds any tools, and are clipped to the bin interior.
    #[serde(default)]
    pub channels: Vec<FingerHole>,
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
            cutout_chamfer: 0.0,
            channels: Vec::new(),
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
    /// The finger holes that ride on this pocket's tool (same frame as the outline).
    #[serde(default)]
    pub finger_holes: Vec<FingerHole>,
}

/// The shape of a finger hole: a ball dish, a drill, or one of the flat outlines extruded
/// through the pocket depth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FingerHoleShape {
    #[default]
    Circle,
    Cylinder,
    Square,
    Rectangle,
    FilletedRectangle,
    Stadium,
    RoundedSquare,
}

/// A finger hole: the scoop that lets a finger lift a tool out of its pocket.
///
/// `x` and `y` are in the same frame as the pocket outline it belongs to (the bin layout
/// frame, mm from the bin's top-left, y down). The remaining measurements are millimetres:
/// `radius` is the radius for the round shapes and half the side for squares; `width` and
/// `height` apply to the rectangular family (defaulting to `2 * radius`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FingerHole {
    pub x: f64,
    pub y: f64,
    #[serde(default = "default_radius")]
    pub radius: f64,
    #[serde(default)]
    pub shape: FingerHoleShape,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default)]
    pub corner_radius: Option<f64>,
    #[serde(default)]
    pub depth_override: Option<f64>,
}

fn default_radius() -> f64 {
    15.0
}
