use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use super::action::ShowCalibration;
use crate::shared::lib::errors::AppError;

#[derive(Serialize)]
pub struct CalibrationBody {
    /// When the run that listens now ends, in milliseconds since the Unix epoch.
    running_until: Option<i64>,
    cameras: Vec<CameraBody>,
}

#[derive(Serialize)]
pub struct CameraBody {
    camera: String,
    /// Decibels over the background that raise a `Sound` event.
    threshold_db: f64,
    /// `saved` or `config`.
    source: &'static str,
    last: Option<LastBody>,
}

#[derive(Serialize)]
pub struct LastBody {
    started_at: i64,
    minutes: u32,
    finished_at: Option<i64>,
    windows: i64,
    background_db: Option<f64>,
    p95_db: Option<f64>,
    p99_db: Option<f64>,
    peak_db: Option<f64>,
    suggested_db: Option<f64>,
    error: Option<String>,
}

/// `GET /local/calibration` and `GET /api/calibration`.
pub async fn handle(State(show_calibration): State<Arc<ShowCalibration>>) -> Result<Json<CalibrationBody>, AppError> {
    let view = show_calibration.run().await?;
    Ok(Json(CalibrationBody {
        running_until: view.running_until,
        cameras: view
            .cameras
            .into_iter()
            .map(|camera| CameraBody {
                camera: camera.camera,
                threshold_db: camera.threshold_db,
                source: if camera.saved { "saved" } else { "config" },
                last: camera.last.map(|last| LastBody {
                    started_at: last.started_at,
                    minutes: last.minutes,
                    finished_at: last.finished_at,
                    windows: last.windows,
                    background_db: last.background_db,
                    p95_db: last.p95_db,
                    p99_db: last.p99_db,
                    peak_db: last.peak_db,
                    suggested_db: last.suggested_db,
                    error: last.error,
                }),
            })
            .collect(),
    }))
}
