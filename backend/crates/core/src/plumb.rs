//! Straighten a traced outline's long axis onto the nearer of horizontal and vertical.
//!
//! A tool lies on the paper at whatever angle the photo caught it, so the traced ring and the
//! whole-tool rules that name a long axis (the thickness profile's default axis, tip and back)
//! point at a tilted line. The estimator is the **area second moments** of the filled ring
//! (shoelace, holes subtracted): the principal axis of the area covariance, turned so the
//! angle is the smaller of the two to horizontal or vertical (correction in (−45°, 45°]).
//!
//! Pure geometry on `Point` rings: no model, no kernel, no I/O.

use crate::Point;

/// An outline whose axis ratio is below this has no long axis worth straightening: a square
/// or a disc has none, so any rotation would be noise.
pub const MIN_AXIS_RATIO: f64 = 1.1;

/// The plumb rotation for a ring and its holes, in degrees (y-down frame, clockwise positive
/// on screen): the correction that brings the long axis onto the nearer of the axes. `0.0`
/// when the ring is round (axis ratio below `MIN_AXIS_RATIO`).
pub fn plumb_rotation(ring: &[Point], holes: &[Vec<Point>]) -> f64 {
    let Some((angle_deg, ratio)) = principal_axis(ring, holes) else {
        return 0.0;
    };
    if ratio < MIN_AXIS_RATIO {
        return 0.0;
    }
    // the nearer axis: at most 45 degrees either way
    let mut a = angle_deg.rem_euclid(180.0);
    if a > 90.0 {
        a -= 180.0;
    }
    // correction is the negative of the tilt; at exactly 45 the two choices tie, take +45
    let mut corr = -a;
    if corr > 45.0 {
        corr -= 90.0;
    } else if corr <= -45.0 {
        corr += 90.0;
    }
    corr
}

/// The principal axis of the filled ring, in degrees, and the axis ratio sqrt(l1/l2) of the
/// area covariance. `None` when the ring encloses no area.
fn principal_axis(ring: &[Point], holes: &[Vec<Point>]) -> Option<(f64, f64)> {
    let mut area = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    let mut ix = 0.0;
    let mut iy = 0.0;
    let mut ixy = 0.0;
    // Shoelace moments of each ring: second moments about the origin, then shifted to the
    // centroid. Holes subtract, so each hole ring enters with the opposite sign.
    for (k, pts) in std::iter::once(ring)
        .chain(holes.iter().map(|h| h.as_slice()))
        .enumerate()
    {
        let sign = if k == 0 { 1.0 } else { -1.0 };
        if pts.len() < 3 {
            continue;
        }
        for i in 0..pts.len() {
            let p = pts[i];
            let q = pts[(i + 1) % pts.len()];
            let cross = p.x * q.y - q.x * p.y;
            area += sign * cross;
            cx += sign * cross * (p.x + q.x);
            cy += sign * cross * (p.y + q.y);
            ix += sign * cross * (p.x * p.x + p.x * q.x + q.x * q.x);
            iy += sign * cross * (p.y * p.y + p.y * q.y + q.y * q.y);
            ixy += sign * cross * (2.0 * p.x * p.y + p.x * q.y + q.x * p.y + 2.0 * q.x * q.y);
        }
    }
    if area.abs() < 1e-9 {
        return None;
    }
    let a = area / 2.0;
    let cx = cx / (6.0 * a);
    let cy = cy / (6.0 * a);
    // second moments about the centroid (a winding flip negates every sum, so normalise:
    // the covariance is positive semi-definite for either winding)
    let orient = if a < 0.0 { -1.0 } else { 1.0 };
    let sec_xx = orient * (ix / 12.0 - a * cx * cx);
    let sec_yy = orient * (iy / 12.0 - a * cy * cy);
    let prod = orient * (ixy / 24.0 - a * cx * cy);
    // theta is the covariance's major-axis direction; with the shoelace sums above sec_xx is
    // the moment about the y axis (∫x²) and sec_yy about the x axis (∫y²)
    let theta = 0.5 * (2.0 * prod).atan2(sec_xx - sec_yy);
    let mid = (sec_xx + sec_yy) / 2.0;
    let dv = (((sec_xx - sec_yy) / 2.0).powi(2) + prod * prod).sqrt();
    let l1 = mid + dv;
    let l2 = mid - dv;
    if l1 <= 0.0 || l2 <= 0.0 {
        return None;
    }
    let ratio = (l1 / l2).sqrt();
    Some((theta.to_degrees(), ratio))
}

/// Rotate a point about the origin by `deg` degrees in a y-down frame (`rotate_point(p, deg)`
/// takes the +x axis to `(cos deg, sin deg)`).
pub fn rotate_point(p: Point, deg: f64) -> Point {
    let t = deg.to_radians();
    let (s, c) = (t.sin(), t.cos());
    Point {
        x: p.x * c - p.y * s,
        y: p.x * s + p.y * c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f64, h: f64, tilt_deg: f64) -> Vec<Point> {
        let base = vec![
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
        ];
        base.into_iter()
            .map(|p| rotate_point(p, tilt_deg))
            .collect()
    }

    #[test]
    fn a_tilted_rectangle_reports_its_tilt() {
        // a 100 x 20 bar tilted +20 degrees: the correction is -20 (back to flat)
        let r = plumb_rotation(&rect(100.0, 20.0, 20.0), &[]);
        assert!((r - -20.0).abs() < 0.01, "got {r}");
    }

    #[test]
    fn a_bar_far_from_the_axis_turns_the_short_way() {
        // an axis 60 degrees from +x turns +30, not -60: the nearer of horizontal and vertical
        let r = plumb_rotation(&rect(100.0, 20.0, 60.0), &[]);
        assert!((r - 30.0).abs() < 0.01, "got {r}");
    }

    #[test]
    fn a_flat_bar_is_already_plumb() {
        let r = plumb_rotation(&rect(100.0, 20.0, 0.0), &[]);
        assert!(r.abs() < 0.01, "got {r}");
    }

    #[test]
    fn a_square_has_no_plumb_rotation() {
        let r = plumb_rotation(&rect(40.0, 40.0, 12.0), &[]);
        assert_eq!(r, 0.0, "a square has no long axis: got {r}");
    }

    #[test]
    fn holes_are_subtracted_from_the_area() {
        // an off-centre square hole near the left end of a horizontal bar pulls the principal
        // axis a little; subtracted, the ring stays near horizontal
        let bar = rect(100.0, 20.0, 0.0);
        let hole: Vec<Point> = vec![
            Point { x: -45.0, y: -8.0 },
            Point { x: -35.0, y: -8.0 },
            Point { x: -35.0, y: 2.0 },
            Point { x: -45.0, y: 2.0 },
        ];
        let r = plumb_rotation(&bar, &[hole]);
        assert!(
            r.abs() < 5.0,
            "hole pulls the axis a little, not over: got {r}"
        );
    }

    #[test]
    fn the_rotation_straightens_with_its_own_sign() {
        // rotating the tilted ring by the reported angle puts its long axis back on an axis
        let tilted = rect(100.0, 20.0, 20.0);
        let r = plumb_rotation(&tilted, &[]);
        let fixed: Vec<Point> = tilted.iter().map(|p| rotate_point(*p, r)).collect();
        let again = plumb_rotation(&fixed, &[]);
        assert!(
            again.abs() < 0.01,
            "after the correction the ring is plumb: got {again}"
        );
    }
}
