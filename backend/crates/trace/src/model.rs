//! ONNX saliency inference: one lazily-loaded session per model, run on a blocking thread.
//!
//! The model is `birefnet-general-lite` (the default, the strongest local model), or `isnet`
//! (the fast one). Both take `[1, 3, 1024, 1024]` float input, normalised per channel, and
//! return a single-channel saliency map. BiRefNet outputs logits (a sigmoid is applied);
//! ISNet outputs probabilities directly. The map is min-max normalised to 0..255 and resized
//! back to the photo's own size.

use image::{GrayImage, RgbImage};
use ndarray::Array4;
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;
use std::path::PathBuf;
use std::sync::Mutex;

/// Which local model to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelChoice {
    BirefnetLite,
    Isnet,
}

impl ModelChoice {
    pub fn name(self) -> &'static str {
        match self {
            ModelChoice::BirefnetLite => "birefnet-general-lite",
            ModelChoice::Isnet => "isnet-general-use",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "birefnet-general-lite" | "birefnet-lite" | "birefnet" => {
                Some(ModelChoice::BirefnetLite)
            }
            "isnet-general-use" | "isnet" => Some(ModelChoice::Isnet),
            _ => None,
        }
    }

    /// The model's input side length and its normalisation constants.
    fn params(self) -> (u32, (f32, f32, f32), (f32, f32, f32)) {
        match self {
            ModelChoice::BirefnetLite => (1024, (0.485, 0.456, 0.406), (0.229, 0.224, 0.225)),
            ModelChoice::Isnet => (1024, (0.5, 0.5, 0.5), (1.0, 1.0, 1.0)),
        }
    }

    /// Whether the raw output is a logit that needs a sigmoid.
    fn needs_sigmoid(self) -> bool {
        matches!(self, ModelChoice::BirefnetLite)
    }
}

/// A model session that loads on first use and is reused afterwards.
pub struct ModelSlot {
    choice: ModelChoice,
    path: PathBuf,
    inner: Mutex<Option<Session>>,
}

impl ModelSlot {
    pub fn new(choice: ModelChoice, path: PathBuf) -> Self {
        Self {
            choice,
            path,
            inner: Mutex::new(None),
        }
    }

    /// The choice this slot runs.
    pub fn choice(&self) -> ModelChoice {
        self.choice
    }

    /// Return the saliency mask for an RGB image, at the image's own size.
    pub fn mask(&self, img: &RgbImage) -> Result<GrayImage, String> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| "model lock poisoned".to_string())?;
        if guard.is_none() {
            let session = Session::builder()
                .map_err(|e| e.to_string())?
                .with_optimization_level(GraphOptimizationLevel::Level3)
                .map_err(|e| e.to_string())?
                .commit_from_file(&self.path)
                .map_err(|e| format!("cannot load {}: {e}", self.path.display()))?;
            *guard = Some(session);
        }
        let session = guard.as_mut().expect("just loaded");
        let (size, mean, std) = self.choice.params();
        let input = preprocess(img, mean, std, size)?;
        let outputs = session
            .run(ort::inputs!["input_image" => input])
            .map_err(|e| e.to_string())?;
        let (shape, data) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| e.to_string())?;
        let s = *shape.last().unwrap_or(&(size as i64)) as usize;
        let count = s * s;
        if data.len() < count {
            return Err("model returned a smaller map than expected".into());
        }
        // sigmoid if the model emits logits, then min-max to 0..255
        let mut vals = Vec::with_capacity(count);
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for &v in data.iter().take(count) {
            let v = if self.choice.needs_sigmoid() {
                1.0 / (1.0 + (-v).exp())
            } else {
                v
            };
            vals.push(v);
            lo = lo.min(v);
            hi = hi.max(v);
        }
        let span = (hi - lo).max(1e-9);
        let mut out = GrayImage::new(s as u32, s as u32);
        for (i, v) in vals.into_iter().enumerate() {
            let n = ((v - lo) / span).clamp(0.0, 1.0);
            out.put_pixel(
                (i % s) as u32,
                (i / s) as u32,
                image::Luma([(n * 255.0) as u8]),
            );
        }
        Ok(resize_nearest(&out, img.width(), img.height()))
    }
}

/// Build the model's `[1, 3, S, S]` float input: resize, scale to 0..1, normalise, NCHW.
fn preprocess(
    img: &RgbImage,
    mean: (f32, f32, f32),
    std: (f32, f32, f32),
    size: u32,
) -> Result<ort::value::Tensor<f32>, String> {
    let small = resize_nearest_rgb(img, size, size);
    let s = size as usize;
    let mut array = Array4::<f32>::zeros((1, 3, s, s));
    for y in 0..s {
        for x in 0..s {
            let p = small.get_pixel(x as u32, y as u32);
            let (r, g, b) = (
                p[0] as f32 / 255.0,
                p[1] as f32 / 255.0,
                p[2] as f32 / 255.0,
            );
            array[[0, 0, y, x]] = (r - mean.0) / std.0;
            array[[0, 1, y, x]] = (g - mean.1) / std.1;
            array[[0, 2, y, x]] = (b - mean.2) / std.2;
        }
    }
    ort::value::Tensor::from_array(array).map_err(|e| e.to_string())
}

fn resize_nearest(img: &GrayImage, w: u32, h: u32) -> GrayImage {
    let mut out = GrayImage::new(w, h);
    let (sw, sh) = (img.width() as f64, img.height() as f64);
    for y in 0..h {
        for x in 0..w {
            let sx = ((x as f64 + 0.5) * sw / w as f64) as u32;
            let sy = ((y as f64 + 0.5) * sh / h as f64) as u32;
            out.put_pixel(
                x,
                y,
                *img.get_pixel(sx.min(img.width() - 1), sy.min(img.height() - 1)),
            );
        }
    }
    out
}

fn resize_nearest_rgb(img: &RgbImage, w: u32, h: u32) -> RgbImage {
    let mut out = RgbImage::new(w, h);
    let (sw, sh) = (img.width() as f64, img.height() as f64);
    for y in 0..h {
        for x in 0..w {
            let sx = ((x as f64 + 0.5) * sw / w as f64) as u32;
            let sy = ((y as f64 + 0.5) * sh / h as f64) as u32;
            out.put_pixel(
                x,
                y,
                *img.get_pixel(sx.min(img.width() - 1), sy.min(img.height() - 1)),
            );
        }
    }
    out
}

/// The default model's environment variable name: `SPORVAERK_MODELS` is a directory holding
/// `birefnet-general-lite.onnx` and `isnet-general-use.onnx`.
pub const MODELS_ENV: &str = "SPORVAERK_MODELS";

/// Resolve a model file: `$SPORVAERK_MODELS/<name>.onnx` or the nix store path of the
/// packaged model.
pub fn model_path(choice: ModelChoice) -> Option<PathBuf> {
    let name = format!("{}.onnx", choice.name());
    if let Ok(dir) = std::env::var(MODELS_ENV) {
        let p = PathBuf::from(dir).join(&name);
        if p.exists() {
            return Some(p);
        }
    }
    // the flake's packaged models directory, passed at build time
    if let Some(dir) = option_env!("SPORVAERK_MODELS_DEFAULT") {
        let p = PathBuf::from(dir).join(&name);
        if p.exists() {
            return Some(p);
        }
    }
    None
}
