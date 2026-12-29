//! Outline smoothing for the geometry kernel: thin `Vec2` converters over the one rule in
//! `sporvaerk-core::smooth`, plus the winding helpers the kernel's sections need.
//!
//! The rule itself (Douglas-Peucker at `0.3 + level * 1.2` mm, Chaikin support points 2 mm in
//! from each corner, three iterations, a 0.05 mm clean) lives in `sporvaerk_core::smooth`
//! because the tracer smooths its rings with it too. "Smooth or simplify first, clearance
//! last": vertex reduction erodes an outline by up to its tolerance, so it is applied before
//! the clearance is grown, and the printed pocket is the previewed shape grown by the clearance.

use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::Vec2;
pub use sporvaerk_core::Point;

pub use sporvaerk_core::smooth::{
    CHAIKIN_CORNER_SPAN_MM, CHAIKIN_ITERATIONS, CLEAN_TOLERANCE_MM, DEFAULT_SMOOTH_LEVEL,
};

fn to_vec2(p: &[Point]) -> Vec<Vec2> {
    p.iter().map(|q| Vec2::new(q.x, q.y)).collect()
}

fn to_point(v: &[Vec2]) -> Vec<Point> {
    v.iter().map(|q| Point { x: q.x, y: q.y }).collect()
}

/// The Douglas-Peucker tolerance for a smoothing level in 0..1, absolute millimetres.
pub fn smooth_epsilon(level: f64) -> f64 {
    sporvaerk_core::smooth::smooth_epsilon(level)
}

/// Douglas-Peucker on a closed ring (the legacy rule: rings of 8 points or fewer are left alone).
pub fn simplify_ring(ring: &[Vec2], tolerance: f64) -> Vec<Vec2> {
    to_vec2(&sporvaerk_core::smooth::simplify_ring(
        &to_point(ring),
        tolerance,
    ))
}

/// Insert Chaikin support points so corner influence is bounded to `corner_span_mm`.
pub fn add_chaikin_support_points(points: &[Vec2], corner_span_mm: f64) -> Vec<Vec2> {
    to_vec2(&sporvaerk_core::smooth::add_chaikin_support_points(
        &to_point(points),
        corner_span_mm,
    ))
}

/// Chaikin corner-cutting subdivision: each edge becomes two points at 1/4 and 3/4.
pub fn chaikin_smooth(points: &[Vec2], iterations: usize) -> Vec<Vec2> {
    to_vec2(&sporvaerk_core::smooth::chaikin_smooth(
        &to_point(points),
        iterations,
    ))
}

/// The smooth step at `level` in 0..1, on a ring in millimetres.
pub fn smooth_ring(ring: &[Vec2], level: f64) -> Vec<Vec2> {
    to_vec2(&sporvaerk_core::smooth::smooth_ring(&to_point(ring), level))
}

/// The plain simplify step: Douglas-Peucker at the caller's tolerance.
pub fn simplify_outline(ring: &[Vec2], tolerance: f64) -> Vec<Vec2> {
    to_vec2(&sporvaerk_core::smooth::simplify_outline(
        &to_point(ring),
        tolerance,
    ))
}

/// The pocket outline for a tool: smooth at `level`, or keep the vertices exactly
/// (`smoothed = false`); the clearance is the caller's to grow afterwards.
pub fn prepare_outline(outline: &[Point], smoothed: bool, level: f64) -> Vec<Point> {
    sporvaerk_core::smooth::prepare_outline(outline, smoothed, level)
}

/// The orientation normalisation the sections need after the y-mirror: the outer ring
/// counter-clockwise, holes clockwise.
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
/// winding is normalised first.
pub fn ring_section_area(ring: &[Vec2]) -> f64 {
    if ring.len() < 3 {
        return 0.0;
    }
    let normalised = normalise_rings(&[ring.to_vec()]);
    let cs = CrossSection::new(normalised);
    cs.area()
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
    fn the_smoothed_rectangle_is_still_the_sixteen_point_rounded_ring() {
        let out = smooth_ring(&rect(), 0.5);
        assert_eq!(out.len(), 16);
        let min_x = out.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let max_x = out.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        assert!((min_x + 20.0).abs() < 1e-9);
        assert!((max_x - 20.0).abs() < 1e-9);
    }

    #[test]
    fn prepare_outline_smooths_or_keeps_the_vertices() {
        let outline: Vec<Point> = rect()
            .into_iter()
            .map(|v| Point { x: v.x, y: v.y })
            .collect();
        let smoothed = prepare_outline(&outline, true, 0.5);
        assert_eq!(smoothed.len(), 16);
        // not smoothed: the 4-point rectangle survives untouched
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
