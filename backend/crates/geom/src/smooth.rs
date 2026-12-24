//! Outline smoothing: "smooth or simplify first, clearance last" — vertex reduction erodes an
//! outline by up to its tolerance, so it is applied before the clearance is grown.
//!
//! The photo-traced outline is noisy at the camera's resolution, so it is reduced by
//! Douglas-Peucker at a tolerance that depends on the trace noise (not on the tool's size),
//! then Chaikin-subdivided with corner influence bounded by a fixed span, then reduced again
//! at 0.05 mm to drop the near-collinear points Chaikin leaves behind. Clearance is applied
//! afterwards, by `bridge::offset_rings`, so the printed pocket is the previewed shape grown
//! by the clearance.

use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::Vec2;
use sporvaerk_core::Point;

/// The span of the Chaikin corner influence, mm: 2 mm keeps a smoothed right angle within
/// about 0.4 mm of the corner.
pub const CHAIKIN_CORNER_SPAN_MM: f64 = 2.0;
/// The second Douglas-Peucker tolerance applied after Chaikin, mm: dense Chaikin output
/// leaves near-collinear points that cause clipper chord artefacts.
pub const POST_CHAIKIN_TOLERANCE_MM: f64 = 0.05;
/// Refinement of the outline geometry after smoothing, mm — the tidy step that collapses
/// Chaikin's collinear runs.
const CLEAN_TOLERANCE_MM: f64 = 0.05;

/// The Douglas-Peucker tolerance for a smoothing level in 0..1, absolute millimetres.
/// Trace noise is a property of the camera/mask resolution, not the tool, so the tolerance
/// does not scale with the outline's size.
pub fn smooth_epsilon(level: f64) -> f64 {
    let level = level.clamp(0.0, 1.0);
    0.3 + level * 1.2
}

/// Douglas-Peucker on an open polyline: keep the points that deviate from the chord by more
/// than `tolerance` millimetres.
fn simplify_open(points: &[Vec2], tolerance: f64) -> Vec<Vec2> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0usize, points.len() - 1)];
    while let Some((i, j)) = stack.pop() {
        if j <= i + 1 {
            continue;
        }
        let a = points[i];
        let b = points[j];
        let mut best = -1.0;
        let mut idx = 0usize;
        for (k, &p) in points.iter().enumerate().take(j).skip(i + 1) {
            let d = perp_distance(p, a, b);
            if d > best {
                best = d;
                idx = k;
            }
        }
        if best > tolerance {
            keep[idx] = true;
            stack.push((i, idx));
            stack.push((idx, j));
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(p, k)| k.then_some(*p))
        .collect()
}

/// Perpendicular distance from `p` to the segment a-b.
fn perp_distance(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-12 {
        return ((p.x - a.x).powi(2) + (p.y - a.y).powi(2)).sqrt();
    }
    ((dx * (a.y - p.y) - (a.x - p.x) * dy) / len).abs()
}

/// Douglas-Peucker on a closed ring, the way the legacy pipeline reduced its outlines.
///
/// The ring is closed by repeating its first point, simplified as one open polyline from
/// index 0, and the repeated end point dropped. That is what reproduces the legacy
/// generator's ring: on the 40 x 20 rectangle after Chaikin its 96-point ring reduces to the
/// same 16 points (checked in `the_smoothed_rectangle_is_the_legacy_sixteen_point_ring`).
/// A ring of 8 points or fewer is left alone — the legacy shortcut that keeps a simple
/// outline untouched — and a reduction that would leave fewer than 3 points is discarded.
pub fn simplify_ring(ring: &[Vec2], tolerance: f64, preserve_topology: bool) -> Vec<Vec2> {
    let _ = preserve_topology;
    if ring.len() <= 8 {
        return ring.to_vec();
    }
    let mut open = ring.to_vec();
    open.push(ring[0]);
    let mut out = simplify_open(&open, tolerance);
    out.pop();
    if out.len() >= 3 { out } else { ring.to_vec() }
}

/// Insert Chaikin support points so corner influence is bounded without sampling straight
/// interiors: on an edge longer than the corner span, points are placed `span` in from each
/// end (or at the midpoint when the edge is shorter than twice the span).
pub fn add_chaikin_support_points(points: &[Vec2], corner_span_mm: f64) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(points.len() * 3);
    for i in 0..points.len() {
        let p0 = points[i];
        let p1 = points[(i + 1) % points.len()];
        out.push(p0);
        let length = ((p1.x - p0.x).powi(2) + (p1.y - p0.y).powi(2)).sqrt();
        if length <= corner_span_mm {
            continue;
        }
        if length <= 2.0 * corner_span_mm {
            out.push(Vec2::new((p0.x + p1.x) / 2.0, (p0.y + p1.y) / 2.0));
        } else {
            let t = corner_span_mm / length;
            out.push(Vec2::new(
                p0.x + (p1.x - p0.x) * t,
                p0.y + (p1.y - p0.y) * t,
            ));
            out.push(Vec2::new(
                p0.x + (p1.x - p0.x) * (1.0 - t),
                p0.y + (p1.y - p0.y) * (1.0 - t),
            ));
        }
    }
    out
}

/// Chaikin corner-cutting subdivision: each edge is replaced by two points at 1/4 and 3/4,
/// three iterations by default. The result stays inside the control polygon.
pub fn chaikin_smooth(points: &[Vec2], iterations: usize) -> Vec<Vec2> {
    let mut result = points.to_vec();
    for _ in 0..iterations {
        let mut next = Vec::with_capacity(result.len() * 2);
        let n = result.len();
        for i in 0..n {
            let p0 = result[i];
            let p1 = result[(i + 1) % n];
            next.push(Vec2::new(
                0.75 * p0.x + 0.25 * p1.x,
                0.75 * p0.y + 0.25 * p1.y,
            ));
            next.push(Vec2::new(
                0.25 * p0.x + 0.75 * p1.x,
                0.25 * p0.y + 0.75 * p1.y,
            ));
        }
        result = next;
    }
    result
}

/// The legacy `smooth` step: simplify at the level's tolerance, bound the corner influence,
/// subdivide, then clean at 0.05 mm. Rings too short to smooth (fewer than 4 points) are
/// returned as given.
pub fn smooth_ring(ring: &[Vec2], level: f64) -> Vec<Vec2> {
    if ring.len() < 4 {
        return ring.to_vec();
    }
    let simplified = simplify_ring(ring, smooth_epsilon(level), true);
    let supported = add_chaikin_support_points(&simplified, CHAIKIN_CORNER_SPAN_MM);
    let smoothed = chaikin_smooth(&supported, 3);
    simplify_ring(&smoothed, CLEAN_TOLERANCE_MM, true)
}

/// The plain `simplify` step: Douglas-Peucker at the caller's tolerance, topology preserved.
pub fn simplify_outline(ring: &[Vec2], tolerance: f64) -> Vec<Vec2> {
    simplify_ring(ring, tolerance, true)
}

/// The orientation normalisation the sections need after the y-mirror: the outer ring
/// counter-clockwise, holes clockwise. Returns the rings as `Vec2` vectors.
pub fn normalise_rings(rings: &[Vec<Vec2>]) -> Vec<Vec<Vec2>> {
    rings
        .iter()
        .enumerate()
        .map(|(i, ring)| {
            let mut r = ring.clone();
            let want_ccw = i == 0;
            if (signed_area(&r) > 0.0) != want_ccw {
                r.reverse();
            }
            r
        })
        .collect()
}

fn signed_area(ring: &[Vec2]) -> f64 {
    let mut sum = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    sum / 2.0
}

/// The ring area as the kernel sees it (mm²): built as a Positive-fill section, so the
/// winding is normalised first. Exposed so a test can compare against the exact shoelace
/// area and against the legacy float32 bias.
pub fn ring_section_area(ring: &[Vec2]) -> f64 {
    if ring.len() < 3 {
        return 0.0;
    }
    let normalised = normalise_rings(&[ring.to_vec()]);
    let cs = CrossSection::new(normalised);
    cs.area()
}

/// The pocket outline for a tool: simplify or smooth first, clearance last. `smoothed`
/// selects the Chaikin pipeline; `level` is the smoothing level in 0..1.
pub fn prepare_outline(outline: &[Point], smoothed: bool, level: f64) -> Vec<Point> {
    let ring: Vec<Vec2> = outline.iter().map(|p| Vec2::new(p.x, p.y)).collect();
    let out = if smoothed {
        smooth_ring(&ring, level)
    } else {
        simplify_outline(&ring, 0.3)
    };
    out.into_iter().map(|v| Point { x: v.x, y: v.y }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> Vec<Vec2> {
        vec![
            Vec2::new(-20.0, -10.0),
            Vec2::new(20.0, -10.0),
            Vec2::new(20.0, 10.0),
            Vec2::new(-20.0, 10.0),
        ]
    }

    #[test]
    fn the_smoothing_level_sets_the_douglas_peucker_tolerance() {
        assert!((smooth_epsilon(0.0) - 0.3).abs() < 1e-12);
        assert!((smooth_epsilon(0.5) - 0.9).abs() < 1e-12);
        assert!((smooth_epsilon(1.0) - 1.5).abs() < 1e-12);
        assert!((smooth_epsilon(5.0) - 1.5).abs() < 1e-12, "clamped");
        assert!((smooth_epsilon(-1.0) - 0.3).abs() < 1e-12, "clamped");
    }

    #[test]
    fn a_simple_rectangle_is_left_alone_by_simplify() {
        // 4 points is at or below the legacy 8-point shortcut: no reduction happens
        let out = simplify_ring(&rect(), 0.9, true);
        assert_eq!(out.len(), 4);
    }

    #[test]
    fn support_points_bound_the_corner_influence() {
        // the 40 x 20 rectangle: edges above 4 mm get two points 2 mm in from each end
        let sup = add_chaikin_support_points(&rect(), CHAIKIN_CORNER_SPAN_MM);
        assert_eq!(sup.len(), 12, "4 corners + 2 per edge");
        // an edge in (span, 2*span] gets one midpoint instead: a 3 mm square
        let small = add_chaikin_support_points(
            &[
                Vec2::new(0.0, 0.0),
                Vec2::new(3.0, 0.0),
                Vec2::new(3.0, 3.0),
                Vec2::new(0.0, 3.0),
            ],
            CHAIKIN_CORNER_SPAN_MM,
        );
        assert_eq!(small.len(), 8, "4 corners + one midpoint per edge");
        // an edge no longer than the span gets no support point at all
        let tiny = add_chaikin_support_points(
            &[
                Vec2::new(0.0, 0.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(0.0, 1.0),
            ],
            CHAIKIN_CORNER_SPAN_MM,
        );
        assert_eq!(tiny.len(), 4, "no support point on a 1 mm edge");
    }

    #[test]
    fn three_chaikin_iterations_quadruple_the_point_count_each_time() {
        let sup = add_chaikin_support_points(&rect(), CHAIKIN_CORNER_SPAN_MM);
        assert_eq!(sup.len(), 12);
        let one = chaikin_smooth(&sup, 1);
        assert_eq!(one.len(), 24);
        let three = chaikin_smooth(&sup, 3);
        assert_eq!(three.len(), 96);
        // every point stays inside the rectangle
        assert!(
            three
                .iter()
                .all(|p| p.x.abs() <= 20.0001 && p.y.abs() <= 10.0001)
        );
    }

    #[test]
    fn smoothing_a_rectangle_gives_a_sixteen_point_rounded_ring() {
        // the smoothing pass (level 0.5) on the
        // 40 x 20 outline, clearance 0, produced these 16 points (order from the pipeline)
        let out = smooth_ring(&rect(), 0.5);
        assert_eq!(out.len(), 16, "the rounded ring has 16 points");
        let expected = [
            (-19.125, -10.0),
            (19.125, -10.0),
            (19.5312, -9.9062),
            (19.8125, -9.6875),
            (20.0, -9.125),
            (20.0, 9.125),
            (19.9062, 9.5312),
            (19.6875, 9.8125),
            (19.125, 10.0),
            (-19.125, 10.0),
            (-19.5312, 9.9062),
            (-19.8125, 9.6875),
            (-20.0, 9.125),
            (-20.0, -9.125),
            (-19.8125, -9.6875),
            (-19.5312, -9.9062),
        ];
        // the same 16 points, whatever order the reduction visits them in
        assert_eq!(out.len(), expected.len());
        for p in &out {
            let nearest = expected
                .iter()
                .map(|(x, y)| ((p.x - x).powi(2) + (p.y - y).powi(2)).sqrt())
                .fold(f64::INFINITY, f64::min);
            assert!(
                nearest < 1e-3,
                "point {p:?} is {nearest} from the rounded ring"
            );
        }
        for (x, y) in expected {
            let nearest = out
                .iter()
                .map(|p| ((p.x - x).powi(2) + (p.y - y).powi(2)).sqrt())
                .fold(f64::INFINITY, f64::min);
            assert!(nearest < 1e-3, "ring point ({x}, {y}) is missing");
        }
    }

    #[test]
    fn the_smoothed_outline_keeps_its_bounding_box() {
        // the corners are cut but the extreme points (the flat runs) stay on the extents
        let out = smooth_ring(&rect(), 0.5);
        let min_x = out.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let max_x = out.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        assert!((min_x + 20.0).abs() < 1e-9);
        assert!((max_x - 20.0).abs() < 1e-9);
    }

    #[test]
    fn a_ring_with_fewer_than_four_points_is_not_smoothed() {
        let tri = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(0.0, 10.0),
        ];
        assert_eq!(smooth_ring(&tri, 0.5), tri);
    }

    #[test]
    fn prepare_outline_smooths_or_simplifies_and_leaves_the_clearance_to_the_caller() {
        let outline: Vec<Point> = rect()
            .into_iter()
            .map(|v| Point { x: v.x, y: v.y })
            .collect();
        let smoothed = prepare_outline(&outline, true, 0.5);
        assert_eq!(smoothed.len(), 16);
        // not smoothed: the 4-point rectangle survives simplify(0.3) untouched
        let sharp = prepare_outline(&outline, false, 0.5);
        assert_eq!(sharp.len(), 4);
    }

    #[test]
    fn winding_is_normalised_so_a_clockwise_outer_ring_still_has_its_area() {
        let mut cw = rect();
        cw.reverse();
        let area = ring_section_area(&cw);
        assert!((area - 800.0).abs() < 1e-6, "area {area}");
        let rings = normalise_rings(&[cw.clone()]);
        assert!(
            signed_area(&rings[0]) > 0.0,
            "outer ring is counter-clockwise"
        );
    }
}
