use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::db::queries;
use crate::entities::alarm_trigger;
use crate::entities::arming::{self, ArmingState, Command, Delays, Mode};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::camera::{self, Camera};
use crate::entities::event;
use crate::shared::infra::db::Db;
use crate::shared::infra::events::{Event, EventKind};
use crate::shared::infra::go2rtc::Go2rtc;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{Media, MediaKind, Notification, Outbox, Severity, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::sign::Signer;
use crate::shared::lib::time::now_ms;

/// Takes one event from any source: counts it, and while guarded keeps it and lets an alarm trigger move the mode.
/// Disarmed, the event reaches only the log.
pub struct HandleEvent {
    db: Db,
    delays: Delays,
    metrics: Arc<Metrics>,
    outbox: Outbox,
    buttons: Buttons,
    /// The config's alarm triggers, while nobody chose others.
    default_triggers: Vec<EventKind>,
    /// Where the first alert of an intrusion takes its picture: go2rtc, the cameras, and the folder for the files.
    pictures: Option<Pictures>,
}

/// What an alert's buttons need: the key that signs them, and the cameras that turn, whose arrows go under an alert
/// they saw.
pub struct Buttons {
    pub signer: Arc<Signer>,
    pub turning: Vec<String>,
}

/// What an alert's picture needs.
pub struct Pictures {
    pub go2rtc: Arc<Go2rtc>,
    pub cameras: Vec<Camera>,
    pub folder: PathBuf,
}

/// How long an alert waits for its picture before it goes without.
const PICTURE_WAIT: Duration = Duration::from_secs(4);
/// How long an alert's picture stays on disk: the delivery and its retries are long over by then.
const PICTURE_KEEP_MS: i64 = 60 * 60 * 1000;

/// What the event did to the guard.
enum Outcome {
    /// The mode moved: from, to.
    Moved(ArmingState, ArmingState),
    /// One more trigger while the intrusion's alert is out: the state, and the triggers so far.
    More(ArmingState, i64),
}

impl HandleEvent {
    pub fn new(
        db: Db,
        delays: Delays,
        metrics: Arc<Metrics>,
        outbox: Outbox,
        buttons: Buttons,
        default_triggers: Vec<EventKind>,
        pictures: Option<Pictures>,
    ) -> Self {
        Self { db, delays, metrics, outbox, buttons, default_triggers, pictures }
    }

    pub async fn run(&self, event: Event) -> Result<(), AppError> {
        self.metrics.add_event(event.kind.as_str());
        let now = now_ms();
        let outcome = self.intrude(&event, now).await?;
        let (from, to, more) = match outcome {
            None => {
                tracing::info!(source = %event.source, kind = event.kind.as_str(), camera = event.camera.as_deref().unwrap_or("-"), "Event");
                return Ok(());
            }
            Some(Outcome::Moved(from, to)) => (Some(from), to, None),
            Some(Outcome::More(state, count)) => (None, state, Some(count)),
        };
        if let Some(from) = &from {
            self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
            tracing::warn!(from = from.mode.as_str(), to = to.mode.as_str(), trigger = to.trigger.as_deref().unwrap_or("-"), "Intrusion");
        }
        let place = match to.trigger.as_deref() {
            Some(place) => Text::new(place, place, place),
            None => Text::new("a camera", "una cámara", "камера"),
        };
        let seconds = self.delays.entry_ms / 1000;
        let (severity, title, mut body) = match to.mode {
            Mode::EntryDelay => (
                Severity::Warning,
                Text::new("Someone came in", "Alguien ha entrado", "Кто-то вошёл"),
                Text::new(
                    format!("{}. Disarm within {seconds} s, or the alarm starts.", place.en),
                    format!("{}. Desactiva la vigilancia en {seconds} s o salta la alarma.", place.es),
                    format!("{}. Снимите охрану за {seconds} с, иначе начнётся тревога.", place.ru),
                ),
            ),
            Mode::Alarm => {
                let what = what(event.kind);
                (
                    Severity::Critical,
                    Text::new("Alarm", "Alarma", "Тревога"),
                    Text::new(
                        format!("{}: {}.", what.en, place.en),
                        format!("{}: {}.", what.es, place.es),
                        format!("{}: {}.", what.ru, place.ru),
                    ),
                )
            }
            _ => return Ok(()),
        };
        if let Some(count) = more {
            // The intrusion's message grows instead of a new one: where it began, the latest trigger, and how many came.
            let what = what(event.kind);
            let camera = event.camera.as_deref().unwrap_or("-");
            body = Text::new(
                format!("Began at {}.\nLatest: {} – {camera}. Triggers so far: {count}.", place.en, what.en),
                format!("Empezó en {}.\nÚltimo: {} – {camera}. Disparos hasta ahora: {count}.", place.es, what.es),
                format!("Началось: {}.\nПоследнее: {} — {camera}. Срабатываний: {count}.", place.ru, what.ru),
            );
        }
        if to.pause_until.is_some_and(|until| now < until) {
            tracing::info!("Notifications are paused: {}", body.en);
            return Ok(());
        }
        let started = self.intrusion_start().await?.unwrap_or(to.since);
        let mut notification = Notification::new(severity, title, body, now);
        notification.incident = Some(arming::incident_key(started));
        notification.actions = arming::intrusion_buttons(
            &self.buttons.signer,
            now,
            started,
            to.mode == Mode::Alarm,
            to.trigger.as_deref(),
            &self.buttons.turning,
        );
        // The first alert carries a picture: the still the source took, such as the people the person detector framed,
        // or else the camera's frame. Its wait never holds up the next event.
        if let (Some(path), true) = (&event.picture, from.is_some()) {
            let bytes = tokio::fs::metadata(path).await.map(|meta| meta.len()).unwrap_or(0);
            tracing::info!(still = %path.display(), bytes, "The alert carries a still");
            notification.media.push(Media { kind: MediaKind::Photo, path: path.clone(), bytes, link: None });
            self.outbox.post(notification);
            return Ok(());
        }
        match (&self.pictures, from.is_some(), event.camera.clone()) {
            (Some(pictures), true, Some(camera)) => {
                let (go2rtc, cameras, folder, outbox) =
                    (pictures.go2rtc.clone(), pictures.cameras.clone(), pictures.folder.clone(), self.outbox.clone());
                tokio::spawn(async move {
                    if let Some(media) = picture(&go2rtc, &cameras, &folder, &camera, now).await {
                        notification.media.push(media);
                    }
                    outbox.post(notification);
                });
            }
            _ => self.outbox.post(notification),
        }
        Ok(())
    }

    async fn intrusion_start(&self) -> Result<Option<i64>, AppError> {
        let mut tx = self.db.begin().await?;
        let started = audit::intrusion_start(&mut tx).await?;
        tx.commit().await?;
        Ok(started)
    }

    /// Keeps the event while guarded and moves the mode on an intrusion: the change, if any.
    async fn intrude(&self, event: &Event, now: i64) -> Result<Option<Outcome>, AppError> {
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        if !state.mode.guards() {
            tx.commit().await?;
            return Ok(None);
        }
        event::create(&mut tx, event).await?;
        // Only the chosen kinds are an intrusion, a person and an opened door by default. Others are only kept.
        let triggers = alarm_trigger::effective(alarm_trigger::list(&mut tx).await?, &self.default_triggers);
        if !triggers.kinds.contains(&event.kind) {
            tx.commit().await?;
            return Ok(None);
        }
        let command = Command::Intrusion { camera: event.camera.clone(), zone: event.zone.clone() };
        let Some(next) = arming::next(&state, &command, now, &self.delays).ok().flatten() else {
            // Already in the entry delay or the alarm: the alert grows.
            let more = match state.mode {
                Mode::EntryDelay | Mode::Alarm => {
                    let kinds: Vec<&str> = triggers.kinds.iter().map(|kind| kind.as_str()).collect();
                    let started = audit::intrusion_start(&mut tx).await?.unwrap_or(state.since);
                    Some(Outcome::More(state.clone(), queries::count_since(&mut tx, started, &kinds).await?))
                }
                _ => None,
            };
            tx.commit().await?;
            return Ok(more);
        };
        arming::update(&mut tx, &next).await?;
        let entry = AuditEntry {
            at: now,
            actor: Actor::System,
            action: "intrusion",
            from_mode: Some(state.mode.as_str()),
            to_mode: Some(next.mode.as_str()),
            detail: Some(format!("{} from {}", event.kind.as_str(), event.source)),
        };
        audit::create(&mut tx, &entry).await?;
        tx.commit().await?;
        Ok(Some(Outcome::Moved(state, next)))
    }
}

/// What a kind of event is, for the alert.
fn what(kind: EventKind) -> Text {
    match kind {
        EventKind::Person => Text::new("A person", "Una persona", "Человек"),
        EventKind::Motion => Text::new("Motion", "Movimiento", "Движение"),
        EventKind::Sound => Text::new("A sound", "Un ruido", "Звук"),
        EventKind::Contact => Text::new("A door or a window opened", "Se abrió una puerta o una ventana", "Открылась дверь или окно"),
        EventKind::Offline => Text::new("A camera went quiet", "Una cámara dejó de responder", "Камера замолчала"),
        EventKind::Online => Text::new("A camera came back", "Una cámara volvió", "Камера вернулась"),
    }
}

/// The camera's picture now, as a file the delivery sends. None when go2rtc doesn't give one in time: the alert
/// goes without.
async fn picture(go2rtc: &Go2rtc, cameras: &[Camera], folder: &PathBuf, camera: &str, now: i64) -> Option<Media> {
    let stream = camera::stream_to_watch(cameras, camera, false).ok()?;
    let jpeg = match tokio::time::timeout(PICTURE_WAIT, go2rtc.frame(&stream)).await {
        Ok(Ok(jpeg)) => jpeg,
        Ok(Err(error)) => {
            tracing::warn!(camera, "No picture for the alert: {error}");
            return None;
        }
        Err(_) => {
            tracing::warn!(camera, "No picture for the alert within {} s", PICTURE_WAIT.as_secs());
            return None;
        }
    };
    tokio::fs::create_dir_all(folder).await.ok()?;
    forget_old(folder, now).await;
    let path = folder.join(format!("{now}-{camera}.jpg"));
    tokio::fs::write(&path, &jpeg).await.ok()?;
    Some(Media { kind: MediaKind::Photo, path, bytes: jpeg.len() as u64, link: None })
}

/// Deletes the alerts' pictures older than [PICTURE_KEEP_MS].
async fn forget_old(folder: &PathBuf, now: i64) {
    let Ok(mut entries) = tokio::fs::read_dir(folder).await else { return };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let name = entry.file_name().to_string_lossy().into_owned();
        let taken = name.split('-').next().and_then(|stamp| stamp.parse::<i64>().ok());
        if taken.is_some_and(|taken| now - taken > PICTURE_KEEP_MS) {
            let _ = tokio::fs::remove_file(entry.path()).await;
        }
    }
}
