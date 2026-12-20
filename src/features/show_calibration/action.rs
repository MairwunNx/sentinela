use crate::entities::calibration::{self, Calibration};
use crate::entities::camera::Camera;
use crate::entities::sound_threshold;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// One camera's threshold in force and what its latest calibration heard.
#[derive(Debug, Clone)]
pub struct CameraCalibration {
    pub camera: String,
    pub threshold_db: f64,
    /// True when an admin set it, false for `detection.sound_threshold_db`.
    pub saved: bool,
    pub last: Option<Calibration>,
}

/// The sound detector's thresholds and the latest calibration.
#[derive(Debug, Clone)]
pub struct CalibrationView {
    /// When the run that listens now ends, if one does.
    pub running_until: Option<i64>,
    pub cameras: Vec<CameraCalibration>,
}

/// Shows each enabled camera's sound threshold and the latest calibration, to every role.
pub struct ShowCalibration {
    db: Db,
    cameras: Vec<String>,
    default_threshold_db: f64,
}

impl ShowCalibration {
    pub fn new(db: Db, cameras: &[Camera], default_threshold_db: f64) -> Self {
        let cameras =
            cameras.iter().filter(|camera| camera.enabled && camera.substream().is_some()).map(|camera| camera.name.clone()).collect();
        Self { db, cameras, default_threshold_db }
    }

    pub async fn run(&self) -> Result<CalibrationView, AppError> {
        let mut tx = self.db.begin().await?;
        let latest = calibration::latest(&mut tx).await?;
        let saved = sound_threshold::list(&mut tx).await?;
        tx.commit().await?;
        let running_until = calibration::running_until(&latest, now_ms());
        let cameras = self
            .cameras
            .iter()
            .map(|camera| {
                let threshold = saved.iter().find(|threshold| &threshold.camera == camera);
                CameraCalibration {
                    camera: camera.clone(),
                    threshold_db: threshold.map_or(self.default_threshold_db, |threshold| threshold.excess_db),
                    saved: threshold.is_some(),
                    last: latest.iter().find(|row| &row.camera == camera).cloned(),
                }
            })
            .collect();
        Ok(CalibrationView { running_until, cameras })
    }
}
