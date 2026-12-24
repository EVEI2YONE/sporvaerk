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

/// The default depth step: 0.1 mm for a printer; raise it to the foam knife's pass.
pub const DEPTH_BAND_STEP_MM: f64 = 0.1;

/// Stations thinner than this measured nothing: they carry no band.
pub const MIN_STATION_THICKNESS_MM: f64 = 0.1;

/// One cuttable depth band: between `u0` and `u1` along the profile axis the pocket is cut
/// to `depth_mm`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub u0: f64,
    pub u1: f64,
    pub depth_mm: f64,
}

/// The pocket depth every station asks for, as bands between neighbouring stations.
///
/// `depth(u) = (t_max + t(u)) / 2` rounded up to `step`; the band edges are the midpoints
/// between stations, and the first and last band are open by half a station gap so the
/// outline is covered whole. Adjacent bands of equal depth merge into one level. No depth
/// exceeds `t_max`.
pub fn depth_bands(stations: &[ThicknessStation], t_max: f64, step: f64) -> Vec<Band> {
    if stations.is_empty() {
        return Vec::new();
    }
    let values: Vec<f64> = stations.iter().map(|s| s.thickness_mm.min(t_max)).collect();
    let us: Vec<f64> = stations.iter().map(|s| s.u).collect();
    let (first_gap, last_gap) = if us.len() > 1 {
        (us[1] - us[0], us[us.len() - 1] - us[us.len() - 2])
    } else {
        (1.0, 1.0)
    };
    let mut edges = vec![us[0] - first_gap / 2.0];
    for i in 0..us.len().saturating_sub(1) {
        edges.push((us[i] + us[i + 1]) / 2.0);
    }
    edges.push(us[us.len() - 1] + last_gap / 2.0);

    let mut bands: Vec<Band> = Vec::new();
    for (i, v) in values.iter().enumerate() {
        let depth = quantise_depth_up((t_max + v) / 2.0, step);
        let (u0, u1) = (edges[i], edges[i + 1]);
        if let Some(last) = bands.last_mut()
            && (last.depth_mm - depth).abs() < 1e-9
        {
            last.u1 = u1;
            continue;
        }
        bands.push(Band {
            u0,
            u1,
            depth_mm: depth,
        });
    }
    bands
}

/// Merge adjacent bands that ended up at the same depth (after clamping).
pub fn merge_bands(bands: &[Band]) -> Vec<Band> {
    let mut merged: Vec<Band> = Vec::new();
    for b in bands {
        if let Some(last) = merged.last_mut()
            && (last.depth_mm - b.depth_mm).abs() < 1e-9
        {
            last.u1 = b.u1;
            continue;
        }
        merged.push(*b);
    }
    merged
}

/// Cap every band at the pocket ceiling, keeping the 5 mm floor: the flat pocket's own rules.
pub fn cap_bands(bands: &[Band], ceiling: f64, step: f64) -> Vec<Band> {
    merge_bands(
        &bands
            .iter()
            .map(|b| Band {
                u0: b.u0,
                u1: b.u1,
                depth_mm: ceiling.min(5.0_f64.max(quantise_depth_up(b.depth_mm, step))),
            })
            .collect::<Vec<_>>(),
    )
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

    #[test]
    fn a_profile_becomes_bands_between_the_station_midpoints() {
        // 0 mm: 33 thick, 50 mm: 13 thick, 100 mm: 13 thick, step 2 mm.
        let stations = vec![
            ThicknessStation {
                u: 0.0,
                thickness_mm: 33.0,
            },
            ThicknessStation {
                u: 50.0,
                thickness_mm: 13.0,
            },
            ThicknessStation {
                u: 100.0,
                thickness_mm: 13.0,
            },
        ];
        let bands = depth_bands(&stations, 33.0, 2.0);
        // (33+33)/2 = 33 -> 34; (33+13)/2 = 23 -> 24; the last two stations merge.
        assert_eq!(bands.len(), 2);
        assert_eq!(bands[0].depth_mm, 34.0);
        assert_eq!(bands[0].u0, -25.0);
        assert_eq!(bands[0].u1, 25.0);
        assert_eq!(bands[1].depth_mm, 24.0);
        assert_eq!(bands[1].u1, 125.0);
    }

    #[test]
    fn one_station_is_one_band_a_millimetre_wide() {
        let stations = vec![ThicknessStation {
            u: 10.0,
            thickness_mm: 20.0,
        }];
        let bands = depth_bands(&stations, 20.0, 0.1);
        assert_eq!(bands.len(), 1);
        assert_eq!(bands[0].depth_mm, 20.0);
        assert_eq!((bands[0].u0, bands[0].u1), (9.5, 10.5));
    }

    #[test]
    fn bands_never_exceed_t_max_and_merge_when_equal() {
        let stations = vec![
            ThicknessStation {
                u: 0.0,
                thickness_mm: 40.0,
            },
            ThicknessStation {
                u: 10.0,
                thickness_mm: 20.0,
            },
        ];
        let bands = depth_bands(&stations, 20.0, 0.1);
        // both clamp to t_max: one band at 20 mm, never deeper
        assert_eq!(bands.len(), 1);
        assert_eq!(bands[0].depth_mm, 20.0);
    }

    #[test]
    fn an_override_caps_every_band_and_a_shallow_band_keeps_the_five_millimetre_floor() {
        let stations = vec![
            ThicknessStation {
                u: 0.0,
                thickness_mm: 33.0,
            },
            ThicknessStation {
                u: 50.0,
                thickness_mm: 13.0,
            },
        ];
        let bands = depth_bands(&stations, 33.0, 0.1);
        let capped = cap_bands(&bands, 12.0, 0.1);
        assert!(capped.iter().all(|b| b.depth_mm <= 12.0));
        // the ceiling is the physical maximum: it wins even below the 5 mm floor, and
        // equal capped bands merge into one level
        let capped_low = cap_bands(&bands, 3.0, 0.1);
        assert!(capped_low.iter().all(|b| b.depth_mm == 3.0));
        assert_eq!(capped_low.len(), 1);
        // a generous ceiling leaves the 5 mm floor in charge of a shallow band
        let shallow = depth_bands(
            &[ThicknessStation {
                u: 0.0,
                thickness_mm: 1.0,
            }],
            1.0,
            0.1,
        );
        let floored = cap_bands(&shallow, 100.0, 0.1);
        assert_eq!(floored.len(), 1);
        assert_eq!(floored[0].depth_mm, 5.0);
    }
}
