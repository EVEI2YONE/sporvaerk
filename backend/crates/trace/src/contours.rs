//! Mask to outlines: the saliency mask's outer borders and holes, simplified, in millimetres.
//!
//! The mask is closed then opened (3×3), its borders are found with imageproc's Suzuki–Abe
//! contour tracer (which labels each border an outer border or a hole), regions under the
//! minimum area are dropped, and each surviving ring is simplified at 1 mm. The result is an
//! outline in millimetres centred on its own bounding box — the tool's own frame.

use image::GrayImage;
use imageproc::contours::{BorderType, find_contours};
use serde::{Deserialize, Serialize};
use sporvaerk_core::Point;

/// One traced tool: its outer ring and any interior holes, in millimetres, centred on the
/// outline's bounding box.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outline {
    pub points: Vec<Point>,
    pub holes: Vec<Vec<Point>>,
    /// The outline's bounding-box centre in the corrected photo, millimetres from the
    /// photo's top-left. The points are relative to this origin (the tool's own frame).
    #[serde(default)]
    pub origin_mm: [f64; 2],
}

/// The simplification tolerance applied to a traced ring, mm (the legacy 1.0 mm).
pub const SIMPLIFY_TOLERANCE_MM: f64 = 1.0;

/// Trace outlines from a mask: rings in pixels, converted to millimetres by `mm_per_px`,
/// simplified at `SIMPLIFY_TOLERANCE_MM`, and centred on each outline's bounding box.
/// Regions whose area is below `min_area_px` are dropped.
pub fn trace_mask(mask: &GrayImage, mm_per_px: f64, min_area_px: f64) -> Vec<Outline> {
    let closed = morph_close(&morph_close(mask, 1), 1);
    let cleaned = morph_open(&closed);
    let contours = find_contours::<i32>(&cleaned);
    // index the contours so a hole can find its parent
    let mut outers: Vec<Option<Vec<[f64; 2]>>> = vec![None; contours.len()];
    let mut holes_of: Vec<Vec<usize>> = vec![Vec::new(); contours.len()];
    for (i, c) in contours.iter().enumerate() {
        let ring: Vec<[f64; 2]> = c.points.iter().map(|p| [p.x as f64, p.y as f64]).collect();
        if c.border_type == BorderType::Outer {
            outers[i] = Some(ring);
        } else if let Some(parent) = c.parent {
            holes_of[parent].push(i);
        }
    }
    let mut out = Vec::new();
    for (i, outer) in outers.iter().enumerate() {
        let Some(ring) = outer else { continue };
        if ring_area(ring).abs() < min_area_px {
            continue;
        }
        let simplified = simplify_ring(ring, SIMPLIFY_TOLERANCE_MM / mm_per_px);
        if simplified.len() < 4 {
            continue;
        }
        let (min_x, max_x) = span(&simplified, 0);
        let (min_y, max_y) = span(&simplified, 1);
        let cx = (min_x + max_x) / 2.0;
        let cy = (min_y + max_y) / 2.0;
        let to_mm = |p: &[f64; 2]| Point {
            x: (p[0] - cx) * mm_per_px,
            y: (p[1] - cy) * mm_per_px,
        };
        let points: Vec<Point> = simplified.iter().map(to_mm).collect();
        let holes: Vec<Vec<Point>> = holes_of[i]
            .iter()
            .filter_map(|&h| contours.get(h))
            .map(|c| {
                c.points
                    .iter()
                    .map(|p| [p.x as f64, p.y as f64])
                    .collect::<Vec<_>>()
            })
            .filter(|r| ring_area(r).abs() >= min_area_px * 0.25)
            .map(|r| {
                let s = simplify_ring(&r, SIMPLIFY_TOLERANCE_MM / mm_per_px);
                s.iter().map(to_mm).collect::<Vec<Point>>()
            })
            .filter(|h| h.len() >= 4)
            .collect();
        out.push(Outline {
            points,
            holes,
            origin_mm: [cx * mm_per_px, cy * mm_per_px],
        });
    }
    // Largest first: the caller keeps `outlines[0]` as the session's outline, and a model
    // that also highlights small things (the fixture's registration dots, say) must not
    // displace the tool.
    out.sort_by(|a, b| {
        outline_area(b)
            .partial_cmp(&outline_area(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// A traced outline's enclosed area in square millimetres (shoelace over its outer ring).
fn outline_area(o: &Outline) -> f64 {
    let ring: Vec<[f64; 2]> = o.points.iter().map(|p| [p.x, p.y]).collect();
    ring_area(&ring).abs()
}

fn span(pts: &[[f64; 2]], axis: usize) -> (f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for p in pts {
        lo = lo.min(p[axis]);
        hi = hi.max(p[axis]);
    }
    (lo, hi)
}

/// 3×3 binary dilation then erosion: close small gaps.
fn morph_close(mask: &GrayImage, _passes: usize) -> GrayImage {
    morph_erode(&morph_dilate(mask))
}

/// 3×3 binary erosion then dilation: remove specks.
fn morph_open(mask: &GrayImage) -> GrayImage {
    morph_dilate(&morph_erode(mask))
}

fn morph_dilate(mask: &GrayImage) -> GrayImage {
    let (w, h) = (mask.width() as i64, mask.height() as i64);
    let mut out = GrayImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let mut on = false;
            'find: for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx >= 0
                        && ny >= 0
                        && nx < w
                        && ny < h
                        && mask.get_pixel(nx as u32, ny as u32).0[0] >= 128
                    {
                        on = true;
                        break 'find;
                    }
                }
            }
            out.put_pixel(x as u32, y as u32, image::Luma([if on { 255 } else { 0 }]));
        }
    }
    out
}

fn morph_erode(mask: &GrayImage) -> GrayImage {
    let (w, h) = (mask.width() as i64, mask.height() as i64);
    let mut out = GrayImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let mut on = true;
            'find: for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx < 0
                        || ny < 0
                        || nx >= w
                        || ny >= h
                        || mask.get_pixel(nx as u32, ny as u32).0[0] < 128
                    {
                        on = false;
                        break 'find;
                    }
                }
            }
            out.put_pixel(x as u32, y as u32, image::Luma([if on { 255 } else { 0 }]));
        }
    }
    out
}

/// Signed area of a pixel ring (shoelace).
fn ring_area(ring: &[[f64; 2]]) -> f64 {
    let mut s = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        s += a[0] * b[1] - b[0] * a[1];
    }
    s / 2.0
}

/// Douglas–Peucker on a closed ring: the ring is closed from index 0, simplified as one open
/// polyline, and the duplicate last point dropped.
fn simplify_ring(ring: &[[f64; 2]], tolerance: f64) -> Vec<[f64; 2]> {
    if ring.len() <= 4 {
        return ring.to_vec();
    }
    let mut open = ring.to_vec();
    open.push(ring[0]);
    let mut out = simplify_open(&open, tolerance);
    out.pop();
    if out.len() >= 3 { out } else { ring.to_vec() }
}

fn simplify_open(points: &[[f64; 2]], tolerance: f64) -> Vec<[f64; 2]> {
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
        let (a, b) = (points[i], points[j]);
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

fn perp_distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-12 {
        return ((p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2)).sqrt();
    }
    ((dx * (a[1] - p[1]) - (a[0] - p[0]) * dy) / len).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mask_with_rect(w: u32, h: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> GrayImage {
        let mut m = GrayImage::new(w, h);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let inside = (x0..x1).contains(&x) && (y0..y1).contains(&y);
            *p = image::Luma([if inside { 255 } else { 0 }]);
        }
        m
    }

    #[test]
    fn a_rectangle_mask_traces_to_a_centred_outline_in_mm() {
        let m = mask_with_rect(300, 200, 100, 70, 200, 130);
        let out = trace_mask(&m, 0.5, 100.0);
        assert_eq!(out.len(), 1, "one region");
        let o = &out[0];
        let (w, h) = {
            let xs: Vec<f64> = o.points.iter().map(|p| p.x).collect();
            let ys: Vec<f64> = o.points.iter().map(|p| p.y).collect();
            (
                xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
                    - xs.iter().cloned().fold(f64::INFINITY, f64::min),
                ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
                    - ys.iter().cloned().fold(f64::INFINITY, f64::min),
            )
        };
        assert!((w - 50.0).abs() < 2.0, "width {w}");
        assert!((h - 30.0).abs() < 2.0, "height {h}");
        let cx = o.points.iter().map(|p| p.x).sum::<f64>() / o.points.len() as f64;
        assert!(cx.abs() < 1.0, "centred x {cx}");
    }

    #[test]
    fn a_tiny_mask_region_is_dropped() {
        let m = mask_with_rect(300, 200, 100, 70, 104, 74);
        let out = trace_mask(&m, 0.5, 500.0);
        assert!(out.is_empty(), "a 4x4 px region is below the minimum area");
    }

    #[test]
    fn the_largest_outline_comes_first() {
        // A big region on the left and a small one on the right, traced together.
        let mut m = GrayImage::new(400, 200);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let big = (40..160).contains(&x) && (40..160).contains(&y);
            let small = (300..330).contains(&x) && (80..110).contains(&y);
            *p = image::Luma([if big || small { 255 } else { 0 }]);
        }
        let out = trace_mask(&m, 0.5, 100.0);
        assert_eq!(out.len(), 2, "two regions");
        assert!(
            !out[0].points.is_empty(),
            "the first outline is the large one"
        );
        let first_w = outline_box_of(&out[0].points);
        let second_w = outline_box_of(&out[1].points);
        assert!(first_w > second_w, "largest first: {first_w} vs {second_w}");
    }

    fn outline_box_of(points: &[Point]) -> f64 {
        let lo = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let hi = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        hi - lo
    }

    #[test]
    fn a_ring_with_a_hole_keeps_the_hole() {
        let mut m = GrayImage::new(300, 200);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let outer = (60..240).contains(&x) && (40..160).contains(&y);
            let inner = (100..200).contains(&x) && (70..130).contains(&y);
            *p = image::Luma([if outer && !inner { 255 } else { 0 }]);
        }
        let out = trace_mask(&m, 0.5, 100.0);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].holes.len(), 1, "the hole is traced");
    }
}
