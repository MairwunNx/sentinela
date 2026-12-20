//! Finds objects in a picture. Features ask the [Detector] port and know no model or runtime: [onnx] runs a model of
//! the DETR family, such as D-FINE, through ONNX Runtime.

pub mod onnx;

use crate::shared::lib::picture::Rect;
use crate::shared::lib::rgb::RgbPicture;

/// One object the model found.
#[derive(Debug, Clone)]
pub struct Found {
    /// The model's label for it, from the labelmap, such as `person`.
    pub label: String,
    /// From 0 to 1.
    pub confidence: f32,
    pub rect: Rect,
}

/// A model that finds objects. It runs on the calling thread and takes it for as long as it thinks: call it from a
/// blocking task.
pub trait Detector: Send + Sync {
    /// The objects it is at least `min_confidence` sure of.
    fn detect(&self, picture: &RgbPicture, min_confidence: f32) -> Result<Vec<Found>, String>;
}
