//! ONNX saliency inference: one lazily-loaded session per model, behind a `Masker` seam.
//!
//! In production the masker is `ModelMasker` (a directory of `.onnx` files): BiRefNet V2
//! (`birefnet-v2` the default — the strongest local model — and `birefnet-v2-lite` the fast
//! one). Both take `[1, 3, 1024, 1024]` float input, normalised per channel, and return a
//! single-channel saliency map as logits (a sigmoid is applied). The map is min-max normalised
//! to 0..255 and resized back to the photo's own size. Tests substitute a `Masker` that paints
//! a known shape, so the tracer is exercised without a model asset.

use image::{GrayImage, RgbImage};
use ndarray::Array4;
use ort::execution_providers::CPUExecutionProvider;
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Which local model to run. Two BiRefNet V2 weights: the full DINOv3-L backbone
/// (`birefnet-v2`, the default) and the lite DINOv3-S+ one (`birefnet-v2-lite`, faster).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModelChoice {
    BirefnetV2,
    BirefnetV2Lite,
}

impl ModelChoice {
    pub fn name(self) -> &'static str {
        match self {
            ModelChoice::BirefnetV2 => "birefnet-v2",
            ModelChoice::BirefnetV2Lite => "birefnet-v2-lite",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "birefnet-v2" | "birefnet-v2-full" | "birefnet2" => Some(ModelChoice::BirefnetV2),
            "birefnet-v2-lite" | "birefnet2-lite" | "birefnet-v2-lite-dis5k" => {
                Some(ModelChoice::BirefnetV2Lite)
            }
            _ => None,
        }
    }

    /// The model's input side length and its normalisation constants.
    fn params(self) -> (u32, (f32, f32, f32), (f32, f32, f32)) {
        match self {
            ModelChoice::BirefnetV2 | ModelChoice::BirefnetV2Lite => {
                (1024, (0.485, 0.456, 0.406), (0.229, 0.224, 0.225))
            }
        }
    }

    /// Whether the raw output is a logit that needs a sigmoid.
    fn needs_sigmoid(self) -> bool {
        matches!(self, ModelChoice::BirefnetV2 | ModelChoice::BirefnetV2Lite)
    }
}

/// Turn an RGB photo into a saliency mask at the photo's own size. The ONNX model in
/// production; a fixed shape in tests.
pub trait Masker: Send + Sync {
    fn mask(&self, img: &RgbImage, choice: ModelChoice) -> Result<GrayImage, String>;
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
            // The CPU arena keeps every buffer a run allocated until the session is
            // dropped, so a second trace allocates on top of the first and the process is
            // killed at the OOM ceiling (measured: BiRefNet peak 6.7 GB, RSS held at 6.7 GB
            // between runs). Disabling it frees the run's buffers when the run ends; the
            // peak a single run needs is unchanged.
            let cpu = CPUExecutionProvider::default()
                .with_arena_allocator(false)
                .build();
            let session = Session::builder()
                .map_err(|e| e.to_string())?
                .with_optimization_level(GraphOptimizationLevel::Level3)
                .map_err(|e| e.to_string())?
                .with_execution_providers([cpu])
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

/// The production masker: a directory of `.onnx` model files, one lazily-loaded session per
/// model choice.
pub struct ModelMasker {
    dir: PathBuf,
    slots: Mutex<HashMap<ModelChoice, Arc<ModelSlot>>>,
}

impl ModelMasker {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            slots: Mutex::new(HashMap::new()),
        }
    }

    /// The masker from the environment: `$SPORVAERK_MODELS`, else the packaged models
    /// directory the flake baked in at build time. None when neither names a directory.
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var(MODELS_ENV)
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .or_else(|| option_env!("SPORVAERK_MODELS_DEFAULT").map(PathBuf::from))?;
        if dir.is_dir() {
            Some(Self::new(dir))
        } else {
            None
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Whether `choice`'s weights are present in this masker's directory.
    pub fn has(&self, choice: ModelChoice) -> bool {
        self.path_for(choice).is_file()
    }

    fn path_for(&self, choice: ModelChoice) -> PathBuf {
        self.dir.join(format!("{}.onnx", choice.name()))
    }
}

impl Masker for ModelMasker {
    fn mask(&self, img: &RgbImage, choice: ModelChoice) -> Result<GrayImage, String> {
        let path = self.path_for(choice);
        if !path.is_file() {
            return Err(format!(
                "model {} is not in {}",
                choice.name(),
                self.dir.display()
            ));
        }
        let slot = {
            let mut slots = self
                .slots
                .lock()
                .map_err(|_| "model lock poisoned".to_string())?;
            slots
                .entry(choice)
                .or_insert_with(|| Arc::new(ModelSlot::new(choice, path)))
                .clone()
        };
        slot.mask(img)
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

/// The environment variable naming the models directory.
pub const MODELS_ENV: &str = "SPORVAERK_MODELS";

/// Resolve a model file: `$SPORVAERK_MODELS/<name>.onnx` (or the packaged directory).
pub fn model_path(choice: ModelChoice) -> Option<PathBuf> {
    let name = format!("{}.onnx", choice.name());
    if let Ok(dir) = std::env::var(MODELS_ENV) {
        let p = PathBuf::from(dir).join(&name);
        if p.exists() {
            return Some(p);
        }
    }
    if let Some(dir) = option_env!("SPORVAERK_MODELS_DEFAULT") {
        let p = PathBuf::from(dir).join(&name);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_v2_models_round_trip_by_name() {
        assert_eq!(ModelChoice::BirefnetV2.name(), "birefnet-v2");
        assert_eq!(ModelChoice::BirefnetV2Lite.name(), "birefnet-v2-lite");
        assert_eq!(
            ModelChoice::from_name("birefnet-v2"),
            Some(ModelChoice::BirefnetV2)
        );
        assert_eq!(
            ModelChoice::from_name("birefnet-v2-lite"),
            Some(ModelChoice::BirefnetV2Lite)
        );
    }

    #[test]
    fn the_removed_models_are_not_known_any_more() {
        assert_eq!(ModelChoice::from_name("isnet"), None);
        assert_eq!(ModelChoice::from_name("isnet-general-use"), None);
        assert_eq!(ModelChoice::from_name("birefnet-general-lite"), None);
        assert_eq!(ModelChoice::from_name("birefnet-lite"), None);
    }
}
