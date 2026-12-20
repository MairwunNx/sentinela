use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::calibration;
use crate::entities::camera::Camera;
use crate::entities::session::{self, Role};
use crate::entities::sound_threshold::{self, SoundThreshold};
use crate::shared::infra::db::Db;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// The bounds of a threshold, in dB over the background.
const LOWEST_DB: f64 = 3.0;
const HIGHEST_DB: f64 = 60.0;

/// What to save.
#[derive(Debug, Clone)]
pub enum Change {
    /// Each camera's own threshold, or none to go back to `detection.sound_threshold_db`.
    Given(Vec<(String, Option<f64>)>),
    /// The latest calibration's suggestion for every camera it heard.
    Suggested,
}

/// Saves the sound thresholds an admin confirmed or chose. The detector takes them within seconds, and the change
/// lands in the journal.
pub struct SetSoundThreshold {
    db: Db,
    cameras: Vec<String>,
}

impl SetSoundThreshold {
    pub fn new(db: Db, cameras: &[Camera]) -> Self {
        Self { db, cameras: cameras.iter().map(|camera| camera.name.clone()).collect() }
    }

    /// The thresholds it saved or dropped: the camera and the new value, none for the config's.
    pub async fn run(&self, actor: Actor, role: Role, change: Change) -> Result<Vec<(String, Option<f64>)>, AppError> {
        session::require_admin(role)?;
        let mut tx = self.db.begin().await?;
        let chosen = match change {
            Change::Given(given) => {
                if given.is_empty() {
                    return Err(AppError::InvalidInput("name at least one camera".into()));
                }
                for (camera, threshold) in &given {
                    if !self.cameras.contains(camera) {
                        return Err(AppError::NotFound(format!("no camera {camera}")));
                    }
                    if let Some(threshold) = threshold
                        && !(LOWEST_DB..=HIGHEST_DB).contains(threshold)
                    {
                        return Err(AppError::Rejected(Text::new(
                            format!("a threshold is {LOWEST_DB} to {HIGHEST_DB} dB over the background"),
                            format!("un umbral va de {LOWEST_DB} a {HIGHEST_DB} dB sobre el fondo"),
                            format!("порог — от {LOWEST_DB} до {HIGHEST_DB} дБ над фоном"),
                        )));
                    }
                }
                given
            }
            Change::Suggested => {
                let suggested: Vec<(String, Option<f64>)> = calibration::latest(&mut tx)
                    .await?
                    .into_iter()
                    .filter(|row| row.finished_at.is_some() && self.cameras.contains(&row.camera))
                    .filter_map(|row| row.suggested_db.map(|suggested| (row.camera, Some(suggested))))
                    .collect();
                if suggested.is_empty() {
                    return Err(AppError::Refused(Text::new(
                        "no finished calibration suggests a threshold yet",
                        "ninguna calibración terminada sugiere un umbral todavía",
                        "ни одна законченная калибровка ещё не предложила порог",
                    )));
                }
                suggested
            }
        };
        let now = now_ms();
        for (camera, threshold) in &chosen {
            match threshold {
                Some(excess_db) => {
                    let row =
                        SoundThreshold { camera: camera.clone(), excess_db: *excess_db, set_at: now, actor: actor.as_str().to_owned() };
                    sound_threshold::put(&mut tx, &row).await?;
                }
                None => sound_threshold::delete(&mut tx, camera).await?,
            }
        }
        let detail = chosen
            .iter()
            .map(|(camera, threshold)| match threshold {
                Some(threshold) => format!("{camera} {threshold:.1} dB"),
                None => format!("{camera} the config's"),
            })
            .collect::<Vec<_>>()
            .join(", ");
        audit::create(
            &mut tx,
            &AuditEntry { at: now, actor, action: "sound-thresholds", from_mode: None, to_mode: None, detail: Some(detail.clone()) },
        )
        .await?;
        tx.commit().await?;
        tracing::info!(actor = actor.as_str(), thresholds = detail, "Sound thresholds set");
        Ok(chosen)
    }
}
