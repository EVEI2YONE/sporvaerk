//! Shadow trimming: peel a cast shadow's pixels off the saliency mask.
//!
//! A saliency model saturates over a hard cast shadow beside a dark tool, so its mask
//! includes the shadow band as if it were tool. The photo still tells them apart: a
//! cast shadow is *dark* but keeps the paper's hue (ambient light dims, it does not
//! recolour), while the tool's dark material is dark *and* hue-shifted from the paper.
//!
//! Measured on a pliers-on-A4 photo at 0.1 mm/px (2100x2970 corrected): paper lum 197,
//! b/g 0.940; black rubber b/g 0.85-0.90; cast shadow b/g 0.95-1.02, lum 45-75.
//!
//! The rule seeds at pixels that are dark and hue-shifted from the paper (tool material)
//! and grows outward through shadow-hued pixels only, so a tool that has the paper's own
//! hue (neutral black, grey, white) is never trimmed. The growth is bounded by
//! `MAX_TRIM_MM`, and the mask's own edge pixels are only peeled when they are shadow-
//! hued, so the outline follows the tool's silhouette instead of the shadow's.

use image::{GrayImage, RgbImage};

/// Luminance below this share of the paper's is "dark".
pub const DARK_FRACTION: f32 = 0.85;
/// A dark pixel whose b/g is within this of the paper's counts as shadow-hued (the shadow
/// often reads slightly *bluer* than the paper; only a hue-shifted tool reads lower).
pub const HUE_MARGIN: f32 = 0.01;
/// A pixel whose b/g is this far below the paper's is the tool's own material.
pub const TOOL_HUE_MARGIN: f32 = 0.03;
/// The deepest a shadow trim may reach on any pixel, millimetres.
pub const MAX_TRIM_MM: f64 = 4.0;
/// Non-shadow pixels the growth may step over to reach more shadow (the mask edge is
/// anti-aliased and the shadow's own hue wiggles within a few pixels).
const SKIP_STEPS: usize = 4;
/// The side of the square smoothing kernel applied to the luminance/hue tests.
const SMOOTH_SIDE: usize = 3;

/// A shadow-trimmed mask and how many pixels were removed.
pub struct Trimmed {
    pub mask: GrayImage,
    pub removed: usize,
}

/// Remove cast-shadow pixels from a tool mask, using the corrected photo's own colours.
///
/// Returns the original mask unchanged when the photo has no bright background to
/// calibrate against (fewer than 200 bright pixels outside the mask), so a photo of a
/// tool that fills the frame is never damaged.
pub fn trim_shadow(photo: &RgbImage, mask: &GrayImage, mm_per_px: f64) -> Trimmed {
    let unchanged = || Trimmed {
        mask: mask.clone(),
        removed: 0,
    };
    let (w, h) = (mask.width() as usize, mask.height() as usize);
    if w == 0
        || h == 0
        || photo.width() as usize != w
        || photo.height() as usize != h
        || mm_per_px <= 0.0
    {
        return unchanged();
    }
    let n = w * h;

    let mut lum = vec![0f32; n];
    let mut hue = vec![0f32; n];
    let mut bright_lum: Vec<f32> = Vec::new();
    let mut bright_hue: Vec<f32> = Vec::new();
    let mask_raw = mask.as_raw();
    for (i, p) in photo.as_raw().as_chunks::<3>().0.iter().enumerate() {
        let l = (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0;
        let g = p[2] as f32 / p[1].max(1) as f32;
        lum[i] = l;
        hue[i] = g;
        if mask_raw[i] == 0 && l > 170.0 {
            bright_lum.push(l);
            bright_hue.push(g);
        }
    }
    if bright_lum.len() < 200 {
        return unchanged();
    }
    let paper_lum = median(&mut bright_lum);
    let paper_hue = median(&mut bright_hue);

    let lums = smooth(&lum, w, h);
    let hues = smooth(&hue, w, h);
    let dark_at = DARK_FRACTION * paper_lum;

    let mut shadow = vec![false; n];
    let mut tool_hue = vec![false; n];
    for i in 0..n {
        if mask_raw[i] == 0 {
            continue;
        }
        shadow[i] = lums[i] < dark_at && hues[i] >= paper_hue - HUE_MARGIN;
        tool_hue[i] = hues[i] < paper_hue - TOOL_HUE_MARGIN;
    }

    // Seed at the tool's own edge (a shadow pixel 4-adjacent to tool-hue material).
    let mut near_tool = tool_hue.clone();
    dilate_in_place(&mut near_tool, w, h);
    let mut frontier: Vec<usize> = (0..n).filter(|&i| shadow[i] && near_tool[i]).collect();
    let mut reached = vec![false; n];

    let max_steps = (MAX_TRIM_MM / mm_per_px).round().max(1.0) as usize;
    let mut walk: Vec<usize> = Vec::new();
    for _ in 0..max_steps {
        if frontier.is_empty() {
            break;
        }
        for &i in &frontier {
            reached[i] = true;
        }
        // Step over up to SKIP_STEPS pixels inside the mask, then take shadow pixels only.
        walk.clear();
        walk.extend_from_slice(&frontier);
        for _ in 0..SKIP_STEPS {
            let mut next: Vec<usize> = Vec::with_capacity(walk.len() * 2);
            for &i in &walk {
                let (x, y) = (i % w, i / w);
                if y > 0 && mask_raw[i - w] > 0 && !reached[i - w] {
                    next.push(i - w);
                }
                if y + 1 < h && mask_raw[i + w] > 0 && !reached[i + w] {
                    next.push(i + w);
                }
                if x > 0 && mask_raw[i - 1] > 0 && !reached[i - 1] {
                    next.push(i - 1);
                }
                if x + 1 < w && mask_raw[i + 1] > 0 && !reached[i + 1] {
                    next.push(i + 1);
                }
            }
            next.sort_unstable();
            next.dedup();
            walk = next;
        }
        frontier = walk
            .iter()
            .copied()
            .filter(|&i| shadow[i] && !reached[i])
            .collect();
    }

    let mut out = GrayImage::new(mask.width(), mask.height());
    let mut removed = 0usize;
    for (i, p) in mask_raw.iter().enumerate() {
        if reached[i] && *p > 0 {
            removed += 1;
            out.as_mut()[i] = 0;
        } else {
            out.as_mut()[i] = *p;
        }
    }
    Trimmed { mask: out, removed }
}

fn median(v: &mut [f32]) -> f32 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v[v.len() / 2]
}

/// Square box average, clamping at the edges.
fn smooth(a: &[f32], w: usize, h: usize) -> Vec<f32> {
    let r = SMOOTH_SIDE / 2;
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut s = 0f32;
            for dy in 0..SMOOTH_SIDE {
                for dx in 0..SMOOTH_SIDE {
                    let yy = (y + dy).saturating_sub(r).min(h - 1);
                    let xx = (x + dx).saturating_sub(r).min(w - 1);
                    s += a[yy * w + xx];
                }
            }
            out[y * w + x] = s / (SMOOTH_SIDE * SMOOTH_SIDE) as f32;
        }
    }
    out
}

fn dilate_in_place(m: &mut [bool], w: usize, h: usize) {
    let src = m.to_vec();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut v = src[i];
            if !v && y > 0 {
                v |= src[i - w];
            }
            if !v && y + 1 < h {
                v |= src[i + w];
            }
            if !v && x > 0 {
                v |= src[i - 1];
            }
            if !v && x + 1 < w {
                v |= src[i + 1];
            }
            m[i] = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A photo of `w x h`: paper everywhere, a dark tool band and an optional shadow band.
    fn photo_with_band(
        w: u32,
        h: u32,
        tool: (u32, u32),
        shadow: Option<(u32, u32)>,
        paper: [u8; 3],
        tool_rgb: [u8; 3],
        shadow_rgb: [u8; 3],
    ) -> RgbImage {
        let mut img = RgbImage::new(w, h);
        for (x, _y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgb(paper);
            if (tool.0..tool.1).contains(&x) {
                *p = image::Rgb(tool_rgb);
            }
            if let Some((s0, s1)) = shadow
                && (s0..s1).contains(&x)
                && !(tool.0..tool.1).contains(&x)
            {
                *p = image::Rgb(shadow_rgb);
            }
        }
        img
    }

    fn mask_span(w: u32, h: u32, x0: u32, x1: u32) -> GrayImage {
        let mut m = GrayImage::new(w, h);
        for (x, _y, p) in m.enumerate_pixels_mut() {
            if (x0..x1).contains(&x) {
                *p = image::Luma([255]);
            }
        }
        m
    }

    // paper 200,198,186 -> b/g 0.939; rubber 62,55,48 -> b/g 0.873 (hue-shifted);
    // shadow 60,55,58 -> b/g 1.055 (paper-hued, bluer).
    const PAPER: [u8; 3] = [200, 198, 186];
    const RUBBER: [u8; 3] = [62, 55, 48];
    const SHADOW: [u8; 3] = [60, 55, 58];

    #[test]
    fn a_shadow_fringe_is_trimmed_off_the_mask() {
        // 300 wide: tool 60..120, shadow 120..150, paper elsewhere; the mask covers 60..150.
        let photo = photo_with_band(300, 100, (60, 120), Some((120, 150)), PAPER, RUBBER, SHADOW);
        let mask = mask_span(300, 100, 60, 150);
        let t = trim_shadow(&photo, &mask, 0.1);
        assert!(t.removed > 0, "shadow pixels were removed");
        let y = 50;
        let right = (0..300)
            .filter(|&x| t.mask.get_pixel(x, y).0[0] > 0)
            .max()
            .unwrap();
        assert!(
            right < 130,
            "right edge {right} should pull back from 149 toward the tool edge 119"
        );
        assert!(
            right >= 115,
            "and must not cut into the tool (edge {right})"
        );
    }

    #[test]
    fn a_neutral_black_tool_is_not_trimmed() {
        // Neutral black has the paper's own hue, so no shadow rule may fire on it.
        let neutral = [40u8, 40, 40];
        let photo = photo_with_band(300, 100, (60, 150), None, PAPER, neutral, SHADOW);
        let mask = mask_span(300, 100, 60, 150);
        let t = trim_shadow(&photo, &mask, 0.1);
        assert_eq!(t.removed, 0, "a neutral-black tool must not be trimmed");
    }

    #[test]
    fn a_mask_without_shadow_is_unchanged() {
        let photo = photo_with_band(300, 100, (60, 120), None, PAPER, RUBBER, SHADOW);
        let mask = mask_span(300, 100, 60, 120);
        let t = trim_shadow(&photo, &mask, 0.1);
        assert_eq!(t.removed, 0, "no shadow in the photo -> no change");
        assert_eq!(t.mask.as_raw(), mask.as_raw());
    }

    #[test]
    fn a_frame_filling_tool_is_left_alone() {
        // No paper visible: fewer than 200 bright background pixels, so no calibration.
        let mut photo = RgbImage::new(100, 100);
        for p in photo.pixels_mut() {
            *p = image::Rgb(RUBBER);
        }
        let mut mask = GrayImage::new(100, 100);
        for p in mask.pixels_mut() {
            *p = image::Luma([255]);
        }
        let t = trim_shadow(&photo, &mask, 0.1);
        assert_eq!(t.removed, 0);
        assert_eq!(t.mask.as_raw(), mask.as_raw());
    }
}
