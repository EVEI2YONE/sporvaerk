//! Perspective correction: warp the sheet's quad to a top-down rectangle at `px_per_mm`.
//!
//! The homography maps the sheet's four corners to a rectangle of the sheet's true millimetre
//! size scaled to `px_per_mm`, and the corrected image is exactly that rectangle: the sheet
//! fills the frame. A tool overhanging the paper is cut off at the sheet's edge — put the tool
//! on the sheet.

use crate::paper::Quad;
use image::RgbImage;

/// A projective transform from source pixels to corrected pixels, row-major 3×3.
#[derive(Clone, Copy, Debug)]
pub struct Homography(pub [f64; 9]);

impl Homography {
    /// Map a source pixel to the corrected image.
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        let m = &self.0;
        let w = m[6] * x + m[7] * y + m[8];
        (
            (m[0] * x + m[1] * y + m[2]) / w,
            (m[3] * x + m[4] * y + m[5]) / w,
        )
    }
}

/// The homography mapping `src` (four points) to `dst` (four points), by solving the eight
/// unknowns of the projective system.
pub fn homography(src: &Quad, dst: &Quad) -> Option<Homography> {
    let mut a = [[0.0f64; 9]; 8];
    for i in 0..4 {
        let (x, y) = (src[i][0], src[i][1]);
        let (u, v) = (dst[i][0], dst[i][1]);
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    let h = solve(a)?;
    Some(Homography([
        h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7], 1.0,
    ]))
}

/// Gaussian elimination with partial pivoting on an 8×9 augmented system.
fn solve(mut a: [[f64; 9]; 8]) -> Option<[f64; 8]> {
    for col in 0..8 {
        let piv = (col..8)
            .max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))
            .unwrap_or(col);
        if a[piv][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, piv);
        let d = a[col][col];
        let pivot = a[col];
        for (r, row) in a.iter_mut().enumerate() {
            if r == col {
                continue;
            }
            let f = row[col] / d;
            for (c, v) in row.iter_mut().enumerate().skip(col) {
                *v -= f * pivot[c];
            }
        }
    }
    let mut out = [0.0; 8];
    for i in 0..8 {
        out[i] = a[i][8] / a[i][i];
    }
    Some(out)
}

/// A corrected photo and its scale.
pub struct Warp {
    pub photo: RgbImage,
    pub mm_per_px: f64,
}

/// Warp the sheet's quad to a top-down rectangle at `px_per_mm`, capped so the corrected
/// image's longest edge stays at or below `max_edge`. The corrected image is the sheet.
pub fn warp_to_sheet(
    src_photo: &RgbImage,
    corners: Quad,
    sheet_mm: (f64, f64),
    px_per_mm: f64,
    max_edge: f64,
) -> Option<Warp> {
    let paper_w = sheet_mm.0 * px_per_mm;
    let paper_h = sheet_mm.1 * px_per_mm;
    // clamp the output so a distant sheet does not produce a giant image; the scale keeps
    // mm/px exact (a corrected pixel is 1 / (px_per_mm * scale) mm)
    let scale = (max_edge / paper_w.max(paper_h)).min(1.0);
    let out_w = (paper_w * scale).round().max(1.0) as u32;
    let out_h = (paper_h * scale).round().max(1.0) as u32;
    let dst: Quad = [
        [0.0, 0.0],
        [out_w as f64, 0.0],
        [out_w as f64, out_h as f64],
        [0.0, out_h as f64],
    ];
    let h = homography(&corners, &dst)?;
    let inv = invert(&h)?;
    let mut out = RgbImage::new(out_w, out_h);
    for y in 0..out_h {
        for x in 0..out_w {
            let (sx, sy) = inv.apply(x as f64 + 0.5, y as f64 + 0.5);
            let px = sx.floor() as i64;
            let py = sy.floor() as i64;
            if px < 0 || py < 0 || px >= src_photo.width() as i64 || py >= src_photo.height() as i64
            {
                continue;
            }
            *out.get_pixel_mut(x, y) = *src_photo.get_pixel(px as u32, py as u32);
        }
    }
    Some(Warp {
        photo: out,
        // the corrected rectangle is `out_w` pixels for `sheet_mm.0` millimetres
        mm_per_px: sheet_mm.0 / out_w as f64,
    })
}

/// Invert a 3×3 homography.
fn invert(h: &Homography) -> Option<Homography> {
    let m = h.0;
    let det = m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6])
        + m[2] * (m[3] * m[7] - m[4] * m[6]);
    if det.abs() < 1e-18 {
        return None;
    }
    let inv = [
        (m[4] * m[8] - m[5] * m[7]) / det,
        (m[2] * m[7] - m[1] * m[8]) / det,
        (m[1] * m[5] - m[2] * m[4]) / det,
        (m[5] * m[6] - m[3] * m[8]) / det,
        (m[0] * m[8] - m[2] * m[6]) / det,
        (m[2] * m[3] - m[0] * m[5]) / det,
        (m[3] * m[7] - m[4] * m[6]) / det,
        (m[1] * m[6] - m[0] * m[7]) / det,
        (m[0] * m[4] - m[1] * m[3]) / det,
    ];
    Some(Homography(inv))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_homography_maps_the_four_corners_to_their_destinations() {
        let src: Quad = [[10.0, 10.0], [210.0, 10.0], [210.0, 310.0], [10.0, 310.0]];
        let dst: Quad = [[0.0, 0.0], [200.0, 0.0], [200.0, 300.0], [0.0, 300.0]];
        let h = homography(&src, &dst).unwrap();
        for i in 0..4 {
            let (x, y) = h.apply(src[i][0], src[i][1]);
            assert!((x - dst[i][0]).abs() < 1e-6, "x {x}");
            assert!((y - dst[i][1]).abs() < 1e-6, "y {y}");
        }
    }

    #[test]
    fn warping_an_a4_sheet_puts_it_at_ten_px_per_mm() {
        let mut img = RgbImage::new(1000, 1400);
        for (x, y, p) in img.enumerate_pixels_mut() {
            let inside = (200..700).contains(&x) && (300..1000).contains(&y);
            *p = if inside {
                image::Rgb([255, 255, 255])
            } else {
                image::Rgb([0, 0, 0])
            };
        }
        let corners: Quad = [
            [200.0, 300.0],
            [700.0, 300.0],
            [700.0, 1000.0],
            [200.0, 1000.0],
        ];
        let w = warp_to_sheet(&img, corners, (210.0, 297.0), 10.0, 4096.0).unwrap();
        assert_eq!((w.photo.width(), w.photo.height()), (2100, 2970));
        assert!((w.mm_per_px - 0.1).abs() < 1e-9);
        // the corrected sheet is white all the way to its top-left corner
        assert!(w.photo.get_pixel(5, 5).0[0] > 200);
    }

    #[test]
    fn a_skewed_quad_is_straightened_and_the_scale_holds() {
        // a sheet photographed as a trapezoid: the top edge shorter than the bottom
        let mut img = RgbImage::new(900, 900);
        for (x, y, p) in img.enumerate_pixels_mut() {
            // the trapezoid is bounded by the lines through the given corners:
            // left edge (150,100)->(250,800), right edge (750,100)->(650,800)
            let t = (y as f64 - 100.0) / 700.0;
            let x0 = 150.0 + 100.0 * t;
            let x1 = 750.0 - 100.0 * t;
            let inside = (x as f64) >= x0 && (x as f64) < x1 && (100..=800).contains(&y);
            *p = if inside {
                image::Rgb([255, 255, 255])
            } else {
                image::Rgb([0, 0, 0])
            };
        }
        let corners: Quad = [
            [150.0, 100.0],
            [750.0, 100.0],
            [650.0, 800.0],
            [250.0, 800.0],
        ];
        let w = warp_to_sheet(&img, corners, (210.0, 297.0), 10.0, 4096.0).unwrap();
        assert!((w.mm_per_px - 0.1).abs() < 1e-9);
        for (x, y) in [(5, 5), (100, 100), (2090, 2960), (1050, 1480)] {
            assert!(w.photo.get_pixel(x, y).0[0] > 200, "pixel {x},{y} is sheet");
        }
    }
}
