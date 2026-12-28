//! Photo tracing: a top-down photo plus a known length gives tool outlines in millimetres.
//!
//! The chain, each step testable without a model:
//!
//! 1. **paper** — the sheet is the largest bright quad; the caller may drag its corners;
//! 2. **scale** — a homography warps the sheet to a top-down rectangle at 10 px/mm (so a
//!    corrected pixel is 0.1 mm), or a two-point reference length scales the photo as-is;
//! 3. **mask** — the ONNX saliency model (`birefnet-v2` default, `birefnet-v2-lite` fast)
//!    returns a soft mask, normalised and resized back to the photo — traced as returned
//!    (no trim: the V2 mask already excludes a cast shadow);
//! 4. **contours** — close/open the mask, trace its outer rings and holes, drop regions under
//!    the minimum area, smooth each ring at the caller's level (`0.3 + 1.2 * level` mm
//!    Douglas-Peucker, Chaikin with a 2 mm corner span, a 0.05 mm clean), and return outlines
//!    in millimetres, centred on each outline's bounding box.

use image::{GrayImage, ImageReader, RgbImage};
use sporvaerk_core::Point;
use std::path::Path;

pub mod contours;
pub mod model;
pub mod paper;
pub mod warp;

pub use contours::{Outline, TraceOutlineError, trace_mask};
pub use model::{MODELS_ENV, Masker, ModelChoice, ModelMasker, ModelSlot, model_path};
pub use paper::{PaperSize, Quad, detect_corners, order_corners, suggest_sheet};
pub use warp::{Homography, homography, warp_to_sheet};

/// The corrected photo's fixed resolution, px per millimetre (the legacy 10).
pub const PX_PER_MM: f64 = 10.0;

/// The corrected photo's longest edge ceiling; a distant sheet would otherwise be hundreds of
/// megapixels at 10 px/mm.
pub const MAX_CORRECTED_EDGE: f64 = 4096.0;

/// A tracing failure.
#[derive(Debug, thiserror::Error)]
pub enum TraceError {
    #[error("cannot read the image: {0}")]
    Image(#[from] image::ImageError),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Bad(String),
    #[error("model error: {0}")]
    Model(String),
}

/// A decoded photo in RGB.
pub struct Photo {
    pub pixels: RgbImage,
}

impl Photo {
    /// Decode a jpeg or png.
    pub fn open(path: &Path) -> Result<Self, TraceError> {
        let img = ImageReader::open(path)?.decode()?;
        Ok(Self {
            pixels: img.to_rgb8(),
        })
    }

    pub fn from_pixels(pixels: RgbImage) -> Self {
        Self { pixels }
    }

    /// Decode jpeg or png bytes (an upload) into RGB.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TraceError> {
        let img = image::load_from_memory(bytes)?;
        Ok(Self {
            pixels: img.to_rgb8(),
        })
    }
}

/// The corrected photo and what it means in millimetres.
pub struct Corrected {
    pub photo: RgbImage,
    pub mm_per_px: f64,
    /// The sheet's size in millimetres when a sheet scaled it; None for a reference pair.
    pub sheet_mm: Option<(f64, f64)>,
}

/// Correct a photo from its four paper corners: warp the sheet to a top-down rectangle at
/// `PX_PER_MM` and return the corrected photo, scale and sheet size.
pub fn correct_from_corners(
    photo: &Photo,
    corners: Quad,
    sheet: PaperSize,
) -> Result<Corrected, TraceError> {
    let mm = sheet.mm();
    let ordered = order_corners(corners);
    let (w_mm, h_mm) = orient_sheet(&ordered, mm);
    let w = warp_to_sheet(
        &photo.pixels,
        ordered,
        (w_mm, h_mm),
        PX_PER_MM,
        MAX_CORRECTED_EDGE,
    )
    .ok_or_else(|| TraceError::Bad("the four corners do not form a usable quad".into()))?;
    Ok(Corrected {
        photo: w.photo,
        mm_per_px: w.mm_per_px,
        sheet_mm: Some((w_mm, h_mm)),
    })
}

/// Correct a photo from a known length between two points on the tool: no warp, the photo
/// as-is, and the pair fixes mm/px for everything in it.
pub fn correct_from_reference(
    photo: Photo,
    start: [f64; 2],
    end: [f64; 2],
    length_mm: f64,
) -> Result<Corrected, TraceError> {
    let px = ((end[0] - start[0]).powi(2) + (end[1] - start[1]).powi(2)).sqrt();
    if px < 5.0 {
        return Err(TraceError::Bad(
            "the two reference points are too close together".into(),
        ));
    }
    if length_mm <= 0.0 || !length_mm.is_finite() {
        return Err(TraceError::Bad(
            "the reference length must be positive".into(),
        ));
    }
    Ok(Corrected {
        photo: photo.pixels,
        mm_per_px: length_mm / px,
        sheet_mm: None,
    })
}

/// Choose the sheet's orientation so its long axis matches the photographed quad: the square
/// (w,h) is returned either as-is or swapped.
fn orient_sheet(corners: &Quad, sheet: (f64, f64)) -> (f64, f64) {
    let est = quad_aspect(corners);
    let (w, h) = sheet;
    let ratio = w / h;
    match est {
        Some(a) if a > 0.0 => {
            if (a / ratio).log10().abs() <= (a * ratio).log10().abs() {
                (w, h)
            } else {
                (h, w)
            }
        }
        _ => {
            let top = ((corners[1][0] - corners[0][0]).powi(2)
                + (corners[1][1] - corners[0][1]).powi(2))
            .sqrt();
            let left = ((corners[3][0] - corners[0][0]).powi(2)
                + (corners[3][1] - corners[0][1]).powi(2))
            .sqrt();
            if top > left { (h, w) } else { (w, h) }
        }
    }
}

/// The aspect ratio of the rectangle behind a quad: the average edge ratio (perspective is
/// mild in a top-down photo).
fn quad_aspect(c: &Quad) -> Option<f64> {
    let dist = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let w = 0.5 * (dist(c[0], c[1]) + dist(c[3], c[2]));
    let h = 0.5 * (dist(c[0], c[3]) + dist(c[1], c[2]));
    if h <= 1e-9 {
        return None;
    }
    Some(w / h)
}

/// The smallest traced region kept, in pixels of the corrected photo: 5000 px unless the
/// scale makes 150 mm² smaller than that.
pub fn min_tool_area_px(mm_per_px: f64) -> f64 {
    (150.0 / (mm_per_px * mm_per_px)).min(5000.0)
}

/// Trace outlines from a corrected photo and its mask: mask -> rings -> mm (smoothed at
/// `level`), centred on each outline's bounding box. Returns the mask beside the outlines,
/// so the overlay the user sees is the geometry the outline was taken from: the model's own
/// mask, unmodified (the r20 shadow trim was removed in r26 — it fired on the tool's steel
/// and shredded the mask).
pub fn trace_corrected_mask(
    corrected: &Corrected,
    mask: &GrayImage,
    level: f64,
    symmetrize: bool,
) -> Result<(Vec<Outline>, GrayImage), TraceOutlineError> {
    let outlines = trace_trimmed_mask(mask, corrected.mm_per_px, level, symmetrize)?;
    Ok((outlines, mask.clone()))
}

/// Trace outlines from a mask that has already been trimmed: rings -> mm, smoothed at `level`.
/// This is also what re-smooths a stored mask without running the model again.
pub fn trace_trimmed_mask(
    mask: &GrayImage,
    mm_per_px: f64,
    level: f64,
    symmetrize: bool,
) -> Result<Vec<Outline>, TraceOutlineError> {
    trace_trimmed_mask_with(mask, mm_per_px, level, symmetrize, None)
}

/// As `trace_trimmed_mask`, with the plumb rotation fixed to `aligned` degrees when given.
pub fn trace_trimmed_mask_with(
    mask: &GrayImage,
    mm_per_px: f64,
    level: f64,
    symmetrize: bool,
    aligned: Option<f64>,
) -> Result<Vec<Outline>, TraceOutlineError> {
    contours::trace_mask_with(
        mask,
        mm_per_px,
        min_tool_area_px(mm_per_px),
        level,
        symmetrize,
        aligned,
    )
}

/// Trace outlines from a corrected photo and its mask (the mask is dropped).
pub fn trace_corrected(
    corrected: &Corrected,
    mask: &GrayImage,
    level: f64,
    symmetrize: bool,
) -> Result<Vec<Outline>, TraceOutlineError> {
    Ok(trace_corrected_mask(corrected, mask, level, symmetrize)?.0)
}

/// The mask inside a stored `mask_png` (the RGBA overlay PNG the trace step serves): the
/// alpha channel is the mask.
pub fn mask_from_png(png: &[u8]) -> Result<GrayImage, TraceError> {
    let img = image::load_from_memory(png)?.to_rgba8();
    let mut mask = GrayImage::new(img.width(), img.height());
    for (x, y, p) in img.enumerate_pixels() {
        mask.put_pixel(x, y, image::Luma([p.0[3]]));
    }
    Ok(mask)
}

/// A traced outline's bounding box in millimetres.
pub fn outline_box(points: &[Point]) -> (f64, f64) {
    if points.is_empty() {
        return (0.0, 0.0);
    }
    let (mut lo_x, mut hi_x, mut lo_y, mut hi_y) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for p in points {
        lo_x = lo_x.min(p.x);
        hi_x = hi_x.max(p.x);
        lo_y = lo_y.min(p.y);
        hi_y = hi_y.max(p.y);
    }
    (hi_x - lo_x, hi_y - lo_y)
}

/// Run the model over a corrected photo and trace its mask into outlines.
pub fn mask_and_trace(
    corrected: &Corrected,
    masker: &dyn Masker,
    choice: ModelChoice,
    level: f64,
    symmetrize: bool,
) -> Result<Vec<Outline>, TraceError> {
    let mask = masker
        .mask(&corrected.photo, choice)
        .map_err(TraceError::Model)?;
    trace_corrected(corrected, &mask, level, symmetrize).map_err(|e| TraceError::Bad(e.to_string()))
}

/// The colour the UI tints the mask overlay with (`--accent` in `ui/src/app.css`): the mask is
/// served as an RGBA PNG whose alpha is the mask, so the browser can lay it over the photo as a
/// translucent accent wash without any blend-mode trickery.
pub const MASK_TINT: [u8; 3] = [0x7a, 0xb8, 0xff];

/// A mask as an RGBA PNG the corrected photo's size: the tint above, alpha = the mask.
pub fn mask_png(mask: &GrayImage) -> Result<Vec<u8>, TraceError> {
    let mut rgba = image::RgbaImage::new(mask.width(), mask.height());
    for (x, y, p) in mask.enumerate_pixels() {
        rgba.put_pixel(
            x,
            y,
            image::Rgba([MASK_TINT[0], MASK_TINT[1], MASK_TINT[2], p.0[0]]),
        );
    }
    let mut buf = std::io::Cursor::new(Vec::new());
    rgba.write_to(&mut buf, image::ImageFormat::Png)
        .map_err(TraceError::Image)?;
    Ok(buf.into_inner())
}

/// A corrected photo as PNG bytes, for a preview response.
pub fn corrected_png(corrected: &Corrected) -> Result<Vec<u8>, TraceError> {
    let mut buf = std::io::Cursor::new(Vec::new());
    corrected
        .photo
        .write_to(&mut buf, image::ImageFormat::Png)
        .map_err(TraceError::Image)?;
    Ok(buf.into_inner())
}

/// The image's media type from its magic bytes: "image/jpeg", "image/png" or
/// "application/octet-stream".
pub fn sniff_image_type(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0xFF, 0xD8]) {
        "image/jpeg"
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else {
        "application/octet-stream"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mask PNG is RGBA the mask's size: the accent tint with the mask as alpha, so the UI
    /// can lay it over the corrected photo as a translucent wash.
    #[test]
    fn the_traced_mask_is_the_model_mask_unmodified() {
        // r26: no shadow trim. The served mask is the model's mask, byte for byte, even
        // where its edge sits on shadow-coloured pixels — the r20 trim stripped those and
        // shredded the outline (179 pts / 4176 deg turning against 86 pts / 1048 deg).
        let mut photo = image::RgbImage::new(200, 120);
        for (x, _y, p) in photo.enumerate_pixels_mut() {
            *p = image::Rgb([205, 200, 188]); // paper
            if (40..90).contains(&x) {
                *p = image::Rgb([60, 55, 58]); // shadow-coloured: dark, bluish
            }
        }
        let corrected = Corrected {
            photo,
            mm_per_px: 0.5,
            sheet_mm: None,
        };
        let mut mask = GrayImage::new(200, 120);
        for (x, _y, p) in mask.enumerate_pixels_mut() {
            *p = image::Luma([if (40..120).contains(&x) { 255 } else { 0 }]);
        }
        let (outlines, served) = trace_corrected_mask(&corrected, &mask, 0.5, false).unwrap();
        assert_eq!(
            served.as_raw(),
            mask.as_raw(),
            "the served mask must be the model's mask, unmodified"
        );
        assert_eq!(outlines.len(), 1, "the mask still traces to one outline");
    }

    #[test]
    fn a_mask_png_is_the_tint_with_the_mask_as_alpha() {
        let mut mask = GrayImage::new(4, 3);
        mask.put_pixel(1, 2, image::Luma([255]));
        mask.put_pixel(3, 0, image::Luma([128]));
        let png = mask_png(&mask).unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        let decoded = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!((decoded.width(), decoded.height()), (4, 3));
        assert_eq!(decoded.get_pixel(0, 0).0, [0x7a, 0xb8, 0xff, 0]);
        assert_eq!(decoded.get_pixel(1, 2).0, [0x7a, 0xb8, 0xff, 255]);
        assert_eq!(decoded.get_pixel(3, 0).0, [0x7a, 0xb8, 0xff, 128]);
        // and the mask reads back from that PNG for a re-smooth
        let back = mask_from_png(&png).unwrap();
        assert_eq!((back.width(), back.height()), (4, 3));
        assert_eq!(back.get_pixel(0, 0).0[0], 0);
        assert_eq!(back.get_pixel(1, 2).0[0], 255);
        assert_eq!(back.get_pixel(3, 0).0[0], 128);
    }
}
