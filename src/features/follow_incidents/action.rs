use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::entities::arming::{self, ArmingState, Mode};
use crate::entities::audit;
use crate::entities::incident::{self, Incident, Kind};
use crate::entities::incident_clip::{self, IncidentClip};
use crate::entities::segment::{self, ClipError, Clipper};
use crate::shared::infra::db::Db;
use crate::shared::infra::notify::{Media, MediaKind, Notification, Outbox, Severity, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::sign::Signer;
use crate::shared::lib::time::now_ms;

/// Follows the open incidents as time passes: a sound nobody moved after becomes a warning with its clip, an
/// intrusion gets a clip of each camera with the alert's buttons, and an incident whose window ran out closes and
/// keeps its recordings.
pub struct FollowIncidents {
    db: Db,
    outbox: Outbox,
    clipper: Clipper,
    signer: Arc<Signer>,
    /// The enabled cameras: a CRITICAL alarm sends a clip of each.
    cameras: Vec<String>,
    /// Where the clips wait for their delivery.
    folder: PathBuf,
    timing: Timing,
    retention_ms: i64,
    /// When each open incident last pinned its recordings.
    pinned: Mutex<HashMap<i64, i64>>,
}

/// The incidents' times from the config, in milliseconds.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub window_ms: i64,
    pub sound_follow_ms: i64,
    pub sound_clip_ms: i64,
    pub alarm_clip_ms: i64,
}

/// How long after a span ends its last segment is surely indexed: segments last 2–4 seconds.
const SETTLE_MS: i64 = 6_000;
/// How much of an alarm's clip comes before it began.
const LEAD_MS: i64 = 5_000;
/// An incident keeps the minute before it and the minute after it.
const MARGIN_MS: i64 = 60_000;
/// How often an open incident pins its recordings again, so a long alarm outlives the ring buffer.
const PIN_EVERY_MS: i64 = 60_000;
/// How long a clip stays on disk: its delivery and the retries are long over by then.
const CLIP_KEEP_MS: i64 = 60 * 60 * 1000;

impl FollowIncidents {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        db: Db,
        outbox: Outbox,
        clipper: Clipper,
        signer: Arc<Signer>,
        cameras: Vec<String>,
        folder: PathBuf,
        timing: Timing,
        retention_ms: i64,
    ) -> Self {
        Self { db, outbox, clipper, signer, cameras, folder, timing, retention_ms, pinned: Mutex::default() }
    }

    pub async fn run(&self) -> Result<(), AppError> {
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        let open = incident::open(&mut tx).await?;
        let started = audit::intrusion_start(&mut tx).await?;
        tx.commit().await?;
        for mut incident in open {
            let before = incident.clone();
            let going_on = incident.intrusion_at.is_some_and(|since| arming::incident_is_current(&state, started, since));
            if going_on && state.mode == Mode::Alarm {
                incident.severity = "critical".into();
            }
            match incident.kind {
                Kind::Sound => self.warn_of_sound(&mut incident, &state, now).await?,
                Kind::Intrusion => self.send_clips(&mut incident, &state, going_on, now).await?,
            }
            let quiet = now - incident.last_at > self.timing.window_ms;
            let done = match incident.kind {
                Kind::Sound => incident.warned_at.is_some(),
                Kind::Intrusion => incident.clips_at.is_some() || !going_on,
            };
            let over = state.mode == Mode::Disarmed || (!going_on && quiet && done);
            if over {
                incident.closed_at = Some(now);
                incident.status = "closed".into();
            }
            self.pin(&incident, now, over).await?;
            if incident != before {
                let mut tx = self.db.begin().await?;
                incident::update(&mut tx, &incident).await?;
                tx.commit().await?;
                if over {
                    tracing::info!(
                        id = incident.id,
                        kind = incident.kind.as_str(),
                        severity = incident.severity,
                        summary = incident.summary.as_deref().unwrap_or("-"),
                        "Incident closed"
                    );
                }
            }
        }
        Ok(())
    }

    /// A sound nobody moved after: once `sound_follow` passed, a warning with a clip of the camera that heard it.
    async fn warn_of_sound(&self, incident: &mut Incident, state: &ArmingState, now: i64) -> Result<(), AppError> {
        let (Some(heard), None) = (incident.sound_at, incident.warned_at) else { return Ok(()) };
        let half = self.timing.sound_clip_ms / 2;
        if now < heard + self.timing.sound_follow_ms.max(half + SETTLE_MS) {
            return Ok(());
        }
        incident.warned_at = Some(now);
        // Someone disarmed meanwhile: they are home, the sound was theirs.
        if state.mode != Mode::Armed {
            return Ok(());
        }
        let camera = incident.sound_camera.clone().or_else(|| incident.cameras.first().cloned()).unwrap_or_default();
        let seconds = self.timing.sound_follow_ms / 1000;
        let mut notification = Notification::new(
            Severity::Warning,
            Text::new("A sound, nobody moved", "Un ruido, nadie se movió", "Звук без движения"),
            Text::new(
                format!(
                    "{camera} heard a sound at {}, and no camera saw motion within {seconds} s. Listen to the clip: a firecracker, or something at home?",
                    clock(heard)
                ),
                format!(
                    "{camera} oyó un ruido a las {}, y ninguna cámara vio movimiento en {seconds} s. Escucha el clip: ¿un petardo o algo en casa?",
                    clock(heard)
                ),
                format!(
                    "{camera} услышала звук в {}, и за {seconds} с ни одна камера не увидела движения. Послушайте клип: петарда или что-то дома?",
                    clock(heard)
                ),
            ),
            now,
        );
        notification.incident = Some(format!("sound-{heard}"));
        notification.actions = arming::warning_buttons(&self.signer, now);
        if let Some(media) = self.clip(incident, &camera, heard - half, heard + half, now).await? {
            notification.media.push(media);
        }
        if arming::mutes(state, notification.severity, now) {
            tracing::info!("Notifications are paused: {}", notification.body.en);
        } else {
            self.outbox.post(notification);
        }
        Ok(())
    }

    /// The clips of an intrusion, once they are recorded: every camera for an alarm, the cameras that saw it for an
    /// entry delay. Each comes as its own message with the alert's buttons. A guard disarmed by then gets none.
    async fn send_clips(&self, incident: &mut Incident, state: &ArmingState, going_on: bool, now: i64) -> Result<(), AppError> {
        let (Some(since), None) = (incident.intrusion_at, incident.clips_at) else { return Ok(()) };
        let (from, to) = (since - LEAD_MS, since - LEAD_MS + self.timing.alarm_clip_ms);
        if now < to + SETTLE_MS {
            return Ok(());
        }
        incident.clips_at = Some(now);
        if !going_on {
            return Ok(());
        }
        let alarm = state.mode == Mode::Alarm;
        let (severity, cameras) =
            if alarm { (Severity::Critical, self.cameras.clone()) } else { (Severity::Warning, incident.cameras.clone()) };
        for camera in cameras {
            let Some(media) = self.clip(incident, &camera, from, to, now).await? else { continue };
            let seconds = (to - from) / 1000;
            let mut notification = Notification::new(
                severity,
                Text::new(format!("🎬 {camera}"), format!("🎬 {camera}"), format!("🎬 {camera}")),
                Text::new(
                    format!("{seconds} s with sound from {}, as the {} began.", clock(from), if alarm { "alarm" } else { "entry delay" }),
                    format!(
                        "{seconds} s con sonido desde las {}, cuando empezó {}.",
                        clock(from),
                        if alarm { "la alarma" } else { "el tiempo de entrada" }
                    ),
                    format!(
                        "{seconds} с со звуком с {}, когда началась {}.",
                        clock(from),
                        if alarm { "тревога" } else { "задержка на вход" }
                    ),
                ),
                now,
            );
            // A key of its own: the clip comes as a new message under the alert, never in place of it. No arrows: a
            // turn shows a new picture, and a clip is the past.
            notification.incident = Some(format!("{}-clip-{camera}", arming::incident_key(since)));
            notification.actions = arming::intrusion_buttons(&self.signer, now, since, false, None, &[]);
            notification.media.push(media);
            if arming::mutes(state, severity, now) {
                tracing::info!("Notifications are paused: {}", notification.body.en);
            } else {
                self.outbox.post(notification);
            }
        }
        Ok(())
    }

    /// Cuts `from`–`to` of a camera's recording, main stream when it fits, notes it in the incident, and leaves the
    /// MP4 on disk for the delivery. None when nothing was recorded: the alert goes without.
    async fn clip(&self, incident: &Incident, camera: &str, from: i64, to: i64, now: i64) -> Result<Option<Media>, AppError> {
        let mut tx = self.db.begin().await?;
        let (stream, segments) = segment::for_clip(&mut tx, camera, from, to).await?;
        tx.commit().await?;
        let cut = match self.clipper.cut(&segments).await {
            Ok(cut) => cut,
            Err(ClipError::Missing(why) | ClipError::Tampered(why) | ClipError::Failed(why)) => {
                tracing::warn!(camera, "No clip for the incident: {why}");
                return Ok(None);
            }
            Err(ClipError::TooLarge) => {
                tracing::warn!(camera, "No clip for the incident: too large");
                return Ok(None);
            }
        };
        let saved = async {
            tokio::fs::create_dir_all(&self.folder).await?;
            forget_old(&self.folder, now).await;
            let path = self.folder.join(format!("{now}-{camera}.mp4"));
            tokio::fs::write(&path, &cut.bytes).await?;
            Ok::<_, std::io::Error>(path)
        }
        .await;
        let path = match saved {
            Ok(path) => path,
            Err(error) => {
                tracing::warn!(camera, "Can't keep the incident's clip: {error}");
                return Ok(None);
            }
        };
        let bytes = cut.bytes.len() as u64;
        let mut tx = self.db.begin().await?;
        let row = IncidentClip {
            incident_id: incident.id,
            camera: camera.to_owned(),
            stream: stream.as_str().to_owned(),
            from_at: cut.from,
            to_at: cut.to,
            bytes: bytes as i64,
        };
        incident_clip::create(&mut tx, &row).await?;
        tx.commit().await?;
        tracing::info!(incident = incident.id, camera, stream = stream.as_str(), bytes, "Incident clip");
        Ok(Some(Media { kind: MediaKind::Video, path, bytes, link: None }))
    }

    /// Holds the incident's recordings, a minute on each side, for `storage.incident_retention_days`: once a minute
    /// while it is open, and once more as it closes.
    async fn pin(&self, incident: &Incident, now: i64, closing: bool) -> Result<(), AppError> {
        let last = self.pinned.lock().expect("the pins' lock holds").get(&incident.id).copied();
        if !closing && last.is_some_and(|last| now - last < PIN_EVERY_MS) {
            return Ok(());
        }
        let mut tx = self.db.begin().await?;
        let held = segment::pin(&mut tx, incident.opened_at - MARGIN_MS, now, now + self.retention_ms).await?;
        tx.commit().await?;
        let mut pinned = self.pinned.lock().expect("the pins' lock holds");
        if closing {
            pinned.remove(&incident.id);
        } else {
            pinned.insert(incident.id, now);
        }
        tracing::debug!(incident = incident.id, held, "Incident recordings pinned");
        Ok(())
    }
}

/// `HH:MM:SS UTC`.
fn clock(at: i64) -> String {
    let seconds = at.div_euclid(1000).rem_euclid(86_400);
    format!("{:02}:{:02}:{:02} UTC", seconds / 3600, seconds % 3600 / 60, seconds % 60)
}

/// Deletes the clips older than [CLIP_KEEP_MS].
async fn forget_old(folder: &Path, now: i64) {
    let Ok(mut entries) = tokio::fs::read_dir(folder).await else { return };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let name = entry.file_name().to_string_lossy().into_owned();
        let taken = name.split('-').next().and_then(|stamp| stamp.parse::<i64>().ok());
        if name.ends_with(".mp4") && taken.is_some_and(|taken| now - taken > CLIP_KEEP_MS) {
            let _ = tokio::fs::remove_file(entry.path()).await;
        }
    }
}
