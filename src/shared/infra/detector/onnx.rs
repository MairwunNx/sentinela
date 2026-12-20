//! A detection model in ONNX, run by ONNX Runtime on one CPU thread. It takes `pixel_values`, the picture stretched to
//! a square and scaled to 0–1, and gives `logits` (queries × classes, before the sigmoid) and `pred_boxes` (the
//! centre, width, and height of each query, in fractions of the picture): the outputs of D-FINE, DEIM, and RT-DETR
//! exported from Hugging Face Transformers.

use std::path::Path;
use std::sync::{Mutex, OnceLock};

use ort::session::Session;
use ort::session::builder::{AutoDevicePolicy, GraphOptimizationLevel};
use ort::value::TensorRef;

use super::{Detector, Found};
use crate::shared::lib::rgb::RgbPicture;

pub struct OnnxDetector {
    /// One run at a time: the detector never takes more than one core.
    session: Mutex<Session>,
    labels: Vec<String>,
    /// The side of the square the model sees, in pixels.
    input: usize,
}

impl OnnxDetector {
    /// Loads the model and its labelmap: a text file with one label a line, in the order of the model's classes.
    pub fn load(model: &Path, labels: &Path, input: u32) -> Result<Self, String> {
        let labels: Vec<String> = std::fs::read_to_string(labels)
            .map_err(|error| format!("Can't read the labelmap {}: {error}", labels.display()))?
            .lines()
            .map(|line| line.trim().to_owned())
            .collect();
        let session = session(model).map_err(|error| format!("Can't load the model {}: {error}", model.display()))?;
        Ok(Self { session: Mutex::new(session), labels, input: input as usize })
    }
}

/// ONNX Runtime allows one environment a process: every model shares it.
static ENVIRONMENT: OnceLock<ort::environment::Environment> = OnceLock::new();

/// A session on the CPU alone, one thread: even on a Mac, where ONNX Runtime would pick CoreML.
fn session(model: &Path) -> ort::Result<Session> {
    let environment = match ENVIRONMENT.get() {
        Some(environment) => environment,
        None => {
            let built = ort::init().with_name("sentinela").build()?;
            ENVIRONMENT.get_or_init(|| built)
        }
    };
    let session = Session::builder(environment)?
        .with_auto_device(AutoDevicePolicy::PreferCPU)?
        .with_optimization_level(GraphOptimizationLevel::Level3)?
        .with_intra_threads(1)?
        .with_inter_threads(1)?
        .commit_from_file(model)?;
    Ok(session)
}

impl Detector for OnnxDetector {
    fn detect(&self, picture: &RgbPicture, min_confidence: f32) -> Result<Vec<Found>, String> {
        // One picture at a time, from scaling to the answer: however many cameras ask, it takes one core.
        let mut session = self.session.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let side = self.input;
        let planes = picture.planes(side, side);
        let tensor = TensorRef::from_array_view(([1usize, 3, side, side], planes.as_slice())).map_err(|error| error.to_string())?;
        let outputs = session.run(ort::inputs!["pixel_values" => tensor]).map_err(|error| error.to_string())?;
        let (shape, logits) = outputs["logits"].try_extract_tensor::<f32>().map_err(|error| error.to_string())?;
        let (_, boxes) = outputs["pred_boxes"].try_extract_tensor::<f32>().map_err(|error| error.to_string())?;
        let (queries, classes) = (shape[1] as usize, shape[2] as usize);
        // The sigmoid grows with the logit: compare logits and take the sigmoid of the winners only.
        let min_logit = (min_confidence / (1.0 - min_confidence)).ln();
        let mut found = Vec::new();
        for query in 0..queries {
            let row = &logits[query * classes..(query + 1) * classes];
            let Some((class, &logit)) = row.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)) else { continue };
            if logit < min_logit {
                continue;
            }
            let [x, y, w, h] = [0, 1, 2, 3].map(|index| f64::from(boxes[query * 4 + index]));
            found.push(Found {
                label: self.labels.get(class).cloned().unwrap_or_else(|| class.to_string()),
                confidence: 1.0 / (1.0 + (-logit).exp()),
                rect: [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0].map(|edge| edge.clamp(0.0, 1.0)),
            });
        }
        Ok(found)
    }
}
