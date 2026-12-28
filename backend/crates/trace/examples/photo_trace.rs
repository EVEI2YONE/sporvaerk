//! Proof: the whole chain on a real photo. Not part of the crate's tests (the model is a
//! 224 MB asset); run explicitly:
//!
//! ```sh
//! ORT_DYLIB_PATH=… cargo run --release -p sporvaerk-trace --example photo_trace -- <photo>
//! ```
use sporvaerk_trace::{
    ModelChoice, ModelSlot, PaperSize, Photo, correct_from_corners, detect_corners, model_path,
    outline_box, trace_corrected,
};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let photo_path = std::env::args().nth(1).expect("photo path");
    let model = std::env::args()
        .nth(2)
        .and_then(|s| ModelChoice::from_name(&s))
        .unwrap_or(ModelChoice::BirefnetV2);
    let photo = Photo::open(&PathBuf::from(&photo_path))?;
    println!("photo {}x{}", photo.pixels.width(), photo.pixels.height());

    let t = std::time::Instant::now();
    let corners = detect_corners(&photo.pixels).ok_or("no sheet detected")?;
    println!("sheet corners {:?} in {:?}", corners, t.elapsed());

    let t = std::time::Instant::now();
    let corrected = correct_from_corners(&photo, corners, PaperSize::A4)?;
    println!(
        "corrected {}x{} mm_per_px {:.5} sheet {:?} in {:?}",
        corrected.photo.width(),
        corrected.photo.height(),
        corrected.mm_per_px,
        corrected.sheet_mm,
        t.elapsed()
    );

    let path = model_path(model).ok_or("model not found")?;
    let slot = ModelSlot::new(model, path);
    let t = std::time::Instant::now();
    let mask = slot.mask(&corrected.photo)?;
    println!(
        "mask {}x{} in {:?}",
        mask.width(),
        mask.height(),
        t.elapsed()
    );

    let t = std::time::Instant::now();
    let outlines = trace_corrected(
        &corrected,
        &mask,
        sporvaerk_core::smooth::DEFAULT_SMOOTH_LEVEL,
        false,
    )
    .expect("the mask traces to an outline");
    for (i, o) in outlines.iter().enumerate() {
        let (w, h) = outline_box(&o.points);
        let next = o.points.iter().cycle().skip(1);
        let (min, max) = o
            .points
            .iter()
            .zip(next)
            .map(|(a, b)| (a.x - b.x).hypot(a.y - b.y))
            .fold((f64::INFINITY, 0.0_f64), |(lo, hi), e| {
                (lo.min(e), hi.max(e))
            });
        println!(
            "outline {i}: {} pts, {} holes, {w:.1} x {h:.1} mm, edges {min:.2}..{max:.2} mm",
            o.points.len(),
            o.holes.len()
        );
    }
    println!("traced {} outline(s) in {:?}", outlines.len(), t.elapsed());
    // also dump the mask as a png for eyeballing
    mask.save("/tmp/trace_mask.png")?;
    corrected.photo.save("/tmp/trace_corrected.png")?;
    Ok(())
}
