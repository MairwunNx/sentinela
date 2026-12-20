use std::sync::Arc;
use std::time::Duration;

use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::calibration::{self, Calibration};
use crate::entities::camera::Camera;
use crate::entities::session::{self, Role};
use crate::entities::sound_threshold;
use crate::shared::infra::db::Db;
use crate::shared::infra::media::Media;
use crate::shared::infra::notify::{Notification, Outbox, Severity, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::loudness::{BackgroundLevel, level_db, percentile};
use crate::shared::lib::time::now_ms;

/// The longest calibration.
const MAX_MINUTES: u32 = 240;
/// How long a camera whose stream broke waits before the next try within the run.
const RETRY: Duration = Duration::from_secs(5);
/// The margin over the loudest background the suggestion keeps, in dB, and the bounds of a suggestion.
const MARGIN_DB: f64 = 6.0;
const LOWEST_DB: f64 = 6.0;
const HIGHEST_DB: f64 = 40.0;

/// A calibration that started.
#[derive(Debug, Clone)]
pub struct Started {
    pub started_at: i64,
    pub ends_at: i64,
    pub cameras: Vec<String>,
}

/// Listens to every enabled camera's background for some minutes, in any mode: go2rtc opens the substream for the
/// run and closes it after. Each camera gets the levels it heard and a suggested threshold, kept in the database,
/// and a notification tells the admins to confirm or change it. The threshold in force changes only when they do.
pub struct CalibrateSound {
    db: Db,
    cameras: Vec<Camera>,
    media: Option<Arc<Media>>,
    outbox: Outbox,
    default_minutes: u32,
    default_threshold_db: f64,
}

impl CalibrateSound {
    pub fn new(
        db: Db,
        cameras: Vec<Camera>,
        media: Option<Arc<Media>>,
        outbox: Outbox,
        default_minutes: u32,
        default_threshold_db: f64,
    ) -> Self {
        let cameras = cameras.into_iter().filter(|camera| camera.enabled && camera.substream().is_some()).collect();
        Self { db, cameras, media, outbox, default_minutes, default_threshold_db }
    }

    /// Starts a run of `minutes`, `detection.calibration_minutes` without them. Only an admin, one run at a time.
    pub async fn run(&self, actor: Actor, role: Role, minutes: Option<u32>) -> Result<Started, AppError> {
        session::require_admin(role)?;
        let minutes = minutes.unwrap_or(self.default_minutes);
        if !(1..=MAX_MINUTES).contains(&minutes) {
            return Err(AppError::Rejected(Text::new(
                format!("a calibration takes 1 to {MAX_MINUTES} minutes"),
                format!("una calibración dura de 1 a {MAX_MINUTES} minutos"),
                format!("калибровка длится от 1 до {MAX_MINUTES} минут"),
            )));
        }
        let Some(media) = self.media.clone() else {
            return Err(AppError::Conflict("no go2rtc.url, so there's no sound to listen to".into()));
        };
        if self.cameras.is_empty() {
            return Err(AppError::Conflict("no enabled camera with a substream".into()));
        }
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let latest = calibration::latest(&mut tx).await?;
        if let Some(ends) = calibration::running_until(&latest, now) {
            let left = ((ends - now).max(0) + 59_999) / 60_000;
            return Err(AppError::Refused(Text::new(
                format!("a calibration already runs, {left} min more"),
                format!("ya hay una calibración en curso, {left} min más"),
                format!("калибровка уже идёт, ещё {left} мин"),
            )));
        }
        for camera in &self.cameras {
            calibration::create(&mut tx, &open_row(now, &camera.name, minutes)).await?;
        }
        audit::create(
            &mut tx,
            &AuditEntry { at: now, actor, action: "calibrate", from_mode: None, to_mode: None, detail: Some(format!("{minutes} min")) },
        )
        .await?;
        tx.commit().await?;
        let started = Started {
            started_at: now,
            ends_at: now + i64::from(minutes) * 60_000,
            cameras: self.cameras.iter().map(|camera| camera.name.clone()).collect(),
        };
        tracing::info!(actor = actor.as_str(), minutes, cameras = started.cameras.join(", "), "Calibration starts");
        let run = Run {
            db: self.db.clone(),
            cameras: self.cameras.clone(),
            media,
            outbox: self.outbox.clone(),
            default_threshold_db: self.default_threshold_db,
            started_at: now,
            minutes,
        };
        tokio::spawn(run.listen());
        Ok(started)
    }
}

fn open_row(started_at: i64, camera: &str, minutes: u32) -> Calibration {
    Calibration {
        started_at,
        camera: camera.to_owned(),
        minutes,
        finished_at: None,
        windows: 0,
        background_db: None,
        p95_db: None,
        p99_db: None,
        peak_db: None,
        suggested_db: None,
        error: None,
    }
}

/// One run in the background, after the request returned.
struct Run {
    db: Db,
    cameras: Vec<Camera>,
    media: Arc<Media>,
    outbox: Outbox,
    default_threshold_db: f64,
    started_at: i64,
    minutes: u32,
}

impl Run {
    async fn listen(self) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(u64::from(self.minutes) * 60);
        let heard = futures_util::future::join_all(self.cameras.iter().map(|camera| hear(&self.media, camera, deadline))).await;
        let finished_at = now_ms();
        let rows: Vec<Calibration> =
            self.cameras.iter().zip(heard).map(|(camera, heard)| self.row(&camera.name, finished_at, heard)).collect();
        match self.save(&rows).await {
            Ok(thresholds) => {
                tracing::info!(minutes = self.minutes, "Calibration done");
                self.outbox.post(notification(&rows, &thresholds, finished_at));
            }
            Err(error) => tracing::error!("Can't save the calibration: {error}"),
        }
    }

    fn row(&self, camera: &str, finished_at: i64, (levels, excesses, error): Heard) -> Calibration {
        let mut row = open_row(self.started_at, camera, self.minutes);
        row.finished_at = Some(finished_at);
        row.windows = levels.len() as i64;
        if levels.is_empty() {
            row.error = Some(error.unwrap_or_else(|| "no sound came".into()));
            return row;
        }
        let mut levels = levels;
        levels.sort_by(f64::total_cmp);
        let mut excesses = excesses;
        excesses.sort_by(f64::total_cmp);
        row.background_db = percentile(&levels, 0.5).map(round_tenth);
        row.p95_db = percentile(&levels, 0.95).map(round_tenth);
        row.p99_db = percentile(&levels, 0.99).map(round_tenth);
        row.peak_db = levels.last().copied().map(round_tenth);
        // The quiet home rises this far over its background once in a thousand windows: the threshold keeps a margin
        // over it.
        row.suggested_db =
            percentile(&excesses, 0.999).map(|loudest| ((loudest + MARGIN_DB).clamp(LOWEST_DB, HIGHEST_DB) * 2.0).round() / 2.0);
        row.error = error;
        row
    }

    /// Saves the rows and reads each camera's threshold in force.
    async fn save(&self, rows: &[Calibration]) -> Result<Vec<(String, f64)>, sqlx::Error> {
        let mut tx = self.db.begin().await?;
        for row in rows {
            calibration::update(&mut tx, row).await?;
        }
        let saved = sound_threshold::list(&mut tx).await?;
        tx.commit().await?;
        Ok(rows
            .iter()
            .map(|row| {
                let current = saved.iter().find(|threshold| threshold.camera == row.camera).map(|threshold| threshold.excess_db);
                (row.camera.clone(), current.unwrap_or(self.default_threshold_db))
            })
            .collect())
    }
}

/// The level of each window, how far it rose over the background, and the last error, if any.
type Heard = (Vec<f64>, Vec<f64>, Option<String>);

/// Listens to one camera until the deadline, opening the stream again when it breaks.
async fn hear(media: &Media, camera: &Camera, deadline: tokio::time::Instant) -> Heard {
    let stream = camera.substream().expect("only cameras with a substream calibrate");
    let (mut levels, mut excesses, mut error) = (Vec::new(), Vec::new(), None);
    let mut background = BackgroundLevel::default();
    while tokio::time::Instant::now() < deadline {
        let mut sound = match media.sound(stream) {
            Ok(sound) => sound,
            Err(why) => {
                error = Some(why);
                tokio::time::sleep_until(deadline.min(tokio::time::Instant::now() + RETRY)).await;
                continue;
            }
        };
        loop {
            match tokio::time::timeout_at(deadline, sound.next()).await {
                Err(_) => return (levels, excesses, error),
                Ok(Some(window)) => {
                    let level = level_db(&window);
                    levels.push(level);
                    if let Some(excess) = background.excess(level) {
                        excesses.push(excess);
                    }
                }
                Ok(None) => {
                    error = Some(format!("the sound of {stream} broke off"));
                    break;
                }
            }
        }
        tokio::time::sleep_until(deadline.min(tokio::time::Instant::now() + RETRY)).await;
    }
    (levels, excesses, error)
}

fn round_tenth(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// What the run heard, for the admins to confirm.
fn notification(rows: &[Calibration], thresholds: &[(String, f64)], at: i64) -> Notification {
    let mut en = Vec::new();
    let mut es = Vec::new();
    let mut ru = Vec::new();
    for row in rows {
        let current = thresholds.iter().find(|(camera, _)| *camera == row.camera).map_or(0.0, |(_, threshold)| *threshold);
        match (row.background_db, row.peak_db, row.suggested_db) {
            (Some(background), Some(peak), Some(suggested)) => {
                en.push(format!(
                    "{}: background {background:.0} dBFS, peak {peak:.0} dBFS. Suggested threshold {suggested:.1} dB over the background, now {current:.1}.",
                    row.camera
                ));
                es.push(format!(
                    "{}: fondo {background:.0} dBFS, pico {peak:.0} dBFS. Umbral sugerido {suggested:.1} dB sobre el fondo, ahora {current:.1}.",
                    row.camera
                ));
                ru.push(format!(
                    "{}: фон {background:.0} dBFS, пик {peak:.0} dBFS. Предлагаемый порог {suggested:.1} дБ над фоном, сейчас {current:.1}.",
                    row.camera
                ));
            }
            _ => {
                let why = row.error.as_deref().unwrap_or("no sound came");
                en.push(format!("{}: heard nothing ({why}).", row.camera));
                es.push(format!("{}: no se oyó nada ({why}).", row.camera));
                ru.push(format!("{}: ничего не слышно ({why}).", row.camera));
            }
        }
    }
    en.push("Open /calibrate to take the suggestion or set your own: /calibrate <camera> <dB>.".into());
    es.push("Abre /calibrate para aplicar la sugerencia o pon la tuya: /calibrate <cámara> <dB>.".into());
    ru.push("Откройте /calibrate, чтобы принять предложение, или задайте свой порог: /calibrate <камера> <дБ>.".into());
    Notification::new(
        Severity::Info,
        Text::new("Calibration done", "Calibración terminada", "Калибровка готова"),
        Text::new(en.join("\n"), es.join("\n"), ru.join("\n")),
        at,
    )
}
