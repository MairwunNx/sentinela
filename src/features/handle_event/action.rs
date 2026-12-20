use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use super::db::queries;
use crate::entities::alarm_trigger;
use crate::entities::arming::{self, ArmingState, Command, Delays, Mode};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::camera::{self, Camera};
use crate::entities::event;
use crate::entities::incident::{self, Incident, Kind};
use crate::entities::incident_still::{self, NewStill};
use crate::shared::infra::db::{Db, Tx};
use crate::shared::infra::events::{Event, EventKind};
use crate::shared::infra::go2rtc::Go2rtc;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{Media, MediaKind, Notification, Outbox, Severity, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::sign::Signer;
use crate::shared::lib::time::now_ms;

/// Takes one event from any source: counts it, and while guarded keeps it, links it into an incident, and lets an
/// alarm trigger move the mode. A sound followed within `sound_follow` by motion or a person on any camera is an
/// intrusion too, whatever the triggers. Disarmed, the event reaches only the log.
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
    /// The upload queue, where an incident's stills wait for the bucket under their keys.
    queue: PathBuf,
    rules: Rules,
}

/// How events link into incidents.
#[derive(Debug, Clone, Copy)]
pub struct Rules {
    /// A new event joins an incident whose latest event is at most this old.
    pub window_ms: i64,
    /// Motion or a person this soon after a sound is an intrusion.
    pub sound_follow_ms: i64,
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
    /// The mode moved: from, to, and whether a sound before the event made it an intrusion.
    Moved(ArmingState, ArmingState, bool),
    /// One more trigger while the intrusion's alert is out: the state, and the triggers so far.
    More(ArmingState, i64),
}

impl HandleEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        db: Db,
        delays: Delays,
        metrics: Arc<Metrics>,
        outbox: Outbox,
        buttons: Buttons,
        default_triggers: Vec<EventKind>,
        pictures: Option<Pictures>,
        queue: PathBuf,
        rules: Rules,
    ) -> Self {
        Self { db, delays, metrics, outbox, buttons, default_triggers, pictures, queue, rules }
    }

    pub async fn run(&self, event: Event) -> Result<(), AppError> {
        self.metrics.add_event(event.kind.as_str());
        let now = now_ms();
        let (outcome, incident_id) = self.intrude(&event, now).await?;
        // A still the source took, such as the people the person detector framed, stays with the incident.
        if let (Some(incident_id), Some(path), Some(camera)) = (incident_id, &event.picture, &event.camera) {
            keep_still(&self.db, &self.queue, incident_id, camera, event.at, path).await;
        }
        let (from, to, more, escalated) = match outcome {
            None => {
                tracing::info!(source = %event.source, kind = event.kind.as_str(), camera = event.camera.as_deref().unwrap_or("-"), "Event");
                return Ok(());
            }
            Some(Outcome::Moved(from, to, escalated)) => (Some(from), to, None, escalated),
            Some(Outcome::More(state, count)) => (None, state, Some(count), false),
        };
        if let Some(from) = &from {
            self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
            tracing::warn!(from = from.mode.as_str(), to = to.mode.as_str(), trigger = to.trigger.as_deref().unwrap_or("-"), "Intrusion");
        }
        let place = match to.trigger.as_deref().map(place) {
            Some(place) => Text::new(&place, &place, &place),
            None => Text::new("a camera", "una cámara", "камера"),
        };
        let seconds = self.delays.entry_ms / 1000;
        let (severity, title, mut body) = match to.mode {
            Mode::EntryDelay => (
                Severity::Warning,
                Text::new("Someone came in", "Alguien ha entrado", "Кто-то вошёл"),
                Text::new(
                    format!("{}{}. Disarm within {seconds} s, or the alarm starts.", heard(escalated).en, place.en),
                    format!("{}{}. Desactiva la vigilancia en {seconds} s o salta la alarma.", heard(escalated).es, place.es),
                    format!("{}{}. Снимите охрану за {seconds} с, иначе начнётся тревога.", heard(escalated).ru, place.ru),
                ),
            ),
            Mode::Alarm => {
                let what = if escalated { after_sound(event.kind) } else { what(event.kind) };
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
        if arming::mutes(&to, severity, now) {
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
                let (db, queue) = (self.db.clone(), self.queue.clone());
                tokio::spawn(async move {
                    if let Some(media) = picture(&go2rtc, &cameras, &folder, &camera, now).await {
                        if let Some(incident_id) = incident_id {
                            keep_still(&db, &queue, incident_id, &camera, now, &media.path).await;
                        }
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

    /// Keeps the event while guarded, links it into an incident, and moves the mode on an intrusion: the change, if
    /// any, and the incident the event joined.
    async fn intrude(&self, event: &Event, now: i64) -> Result<(Option<Outcome>, Option<i64>), AppError> {
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        if !state.mode.guards() {
            tx.commit().await?;
            return Ok((None, None));
        }
        // Only the chosen kinds are an intrusion, a person and an opened door by default. Others are only kept.
        let triggers = alarm_trigger::effective(alarm_trigger::list(&mut tx).await?, &self.default_triggers);
        let trigger = triggers.kinds.contains(&event.kind);
        // The exit delay and a lost link open no incident: the link has its own alerts.
        let watching = matches!(state.mode, Mode::Armed | Mode::EntryDelay | Mode::Alarm)
            && !matches!(event.kind, EventKind::Offline | EventKind::Online);
        let intruding = matches!(state.mode, Mode::EntryDelay | Mode::Alarm);
        let mut current = if watching { self.current(&mut tx, event.at, intruding).await? } else { None };
        // A sound, then within moments motion or a person anywhere: someone is inside, whatever the triggers say. The
        // latest sound counts, not only the one that opened the incident.
        let heard = match &current {
            Some(incident) if incident.id != 0 && incident.sound_at.is_some() => queries::last_sound(&mut tx, incident.id).await?,
            _ => None,
        };
        let escalates = !trigger
            && state.mode == Mode::Armed
            && matches!(event.kind, EventKind::Motion | EventKind::Person)
            && heard.is_some_and(|heard| (0..=self.rules.sound_follow_ms).contains(&(event.at - heard)));

        let mut outcome = None;
        if trigger || escalates {
            let command = Command::Intrusion { camera: event.camera.clone(), zone: event.zone.clone() };
            match arming::next(&state, &command, now, &self.delays).ok().flatten() {
                Some(next) => {
                    arming::update(&mut tx, &next).await?;
                    let cause = if escalates { "sound, then " } else { "" };
                    let entry = AuditEntry {
                        at: now,
                        actor: Actor::System,
                        action: "intrusion",
                        from_mode: Some(state.mode.as_str()),
                        to_mode: Some(next.mode.as_str()),
                        detail: Some(format!("{cause}{} from {}", event.kind.as_str(), event.source)),
                    };
                    audit::create(&mut tx, &entry).await?;
                    if state.mode == Mode::Armed {
                        // A new intrusion: the incident of the sound before it grows into it, or a new one opens.
                        let incident = current.get_or_insert_with(|| opened(Kind::Intrusion, event.at));
                        incident.kind = Kind::Intrusion;
                        incident.intrusion_at = Some(next.since);
                    }
                    outcome = Some(Outcome::Moved(state.clone(), next, escalates));
                }
                // Already in the entry delay or the alarm: the alert grows.
                None if intruding => {
                    let kinds: Vec<&str> = triggers.kinds.iter().map(|kind| kind.as_str()).collect();
                    let started = audit::intrusion_start(&mut tx).await?.unwrap_or(state.since);
                    if current.is_none() {
                        let mut incident = opened(Kind::Intrusion, event.at);
                        incident.intrusion_at = Some(started);
                        current = Some(incident);
                    }
                    outcome = Some(Outcome::More(state.clone(), queries::count_since(&mut tx, started, &kinds).await? + 1));
                }
                None => {}
            }
        } else if watching && event.kind == EventKind::Sound && state.mode == Mode::Armed {
            // A sound alone opens an incident: a warning with a clip, unless someone moves after it.
            let incident = current.get_or_insert_with(|| opened(Kind::Sound, event.at));
            // The first sound, or a new one after the warning went out: its own warning, unless someone moves.
            if incident.sound_at.is_none() || incident.warned_at.is_some() {
                incident.sound_at = Some(event.at);
                incident.sound_camera = event.camera.clone();
                incident.warned_at = None;
            }
        }

        let incident_id = match current {
            Some(mut incident) => {
                let mode = outcome.as_ref().map_or(state.mode, |outcome| match outcome {
                    Outcome::Moved(_, to, _) | Outcome::More(to, _) => to.mode,
                });
                grow(&mut incident, event, mode);
                if incident.id == 0 {
                    Some(incident::create(&mut tx, &incident).await?)
                } else {
                    incident::update(&mut tx, &incident).await?;
                    Some(incident.id)
                }
            }
            None => None,
        };
        event::create(&mut tx, event, incident_id).await?;
        tx.commit().await?;
        Ok((outcome, incident_id))
    }

    /// The open incident a new event joins: the intrusion that goes on, or the one whose latest event is within the
    /// window.
    async fn current(&self, tx: &mut Tx, at: i64, intruding: bool) -> Result<Option<Incident>, AppError> {
        let open = incident::open(tx).await?;
        let started = if intruding { audit::intrusion_start(tx).await? } else { None };
        Ok(open
            .into_iter()
            .rev()
            .find(|incident| (started.is_some() && incident.intrusion_at == started) || at - incident.last_at <= self.rules.window_ms))
    }
}

/// A new incident, not yet saved: its ID is 0.
fn opened(kind: Kind, at: i64) -> Incident {
    Incident {
        id: 0,
        kind,
        opened_at: at,
        last_at: at,
        closed_at: None,
        severity: "info".into(),
        status: "open".into(),
        summary: None,
        cameras: Vec::new(),
        sound_at: None,
        sound_camera: None,
        intrusion_at: None,
        warned_at: None,
        clips_at: None,
        acked_at: None,
        acked_by: None,
        disarmed_at: None,
        disarmed_by: None,
    }
}

/// The longest summary: a long alarm keeps its start and says how much more came.
const SUMMARY_CHARS: usize = 400;

/// Adds the event to the incident: its time, its camera, a step of the summary, and the severity the mode gives.
fn grow(incident: &mut Incident, event: &Event, mode: Mode) {
    incident.last_at = incident.last_at.max(event.at);
    let camera = event.camera.as_deref().unwrap_or("-");
    if event.camera.is_some() && !incident.cameras.iter().any(|name| name == camera) {
        incident.cameras.push(camera.to_owned());
    }
    let step = format!("{camera} {}", event.kind.as_str());
    let summary = incident.summary.get_or_insert_with(String::new);
    if !summary.ends_with(&step) && summary.chars().count() < SUMMARY_CHARS {
        if !summary.is_empty() {
            summary.push_str(" → ");
        }
        summary.push_str(&step);
    }
    let severity = match (mode, incident.kind) {
        (Mode::Alarm, _) => "critical",
        (Mode::EntryDelay, _) | (_, Kind::Sound) => "warning",
        _ => "info",
    };
    if rank(severity) > rank(&incident.severity) {
        incident.severity = severity.to_owned();
    }
}

fn rank(severity: &str) -> u8 {
    match severity {
        "critical" => 2,
        "warning" => 1,
        _ => 0,
    }
}

/// “A sound, then: ”, before the place of an entry delay a sound led to.
fn heard(escalated: bool) -> Text {
    if escalated {
        Text::new("A sound, then motion: ", "Un ruido y luego movimiento: ", "Звук, затем движение: ")
    } else {
        Text::same("")
    }
}

/// What a sound and the event after it are, for the alert.
fn after_sound(kind: EventKind) -> Text {
    match kind {
        EventKind::Person => Text::new("A sound, then a person", "Un ruido y luego una persona", "Звук, затем человек"),
        _ => Text::new("A sound, then motion", "Un ruido y luego movimiento", "Звук, затем движение"),
    }
}

/// Where it happened, for a person: `hallway/entry`, or `terrace` alone where the zone has the camera's name.
fn place(trigger: &str) -> String {
    match trigger.split_once('/') {
        Some((camera, zone)) if camera == zone => camera.to_owned(),
        _ => trigger.to_owned(),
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

/// Copies a still into the upload queue under its key and indexes it, so the incident keeps it after the file of
/// the alert goes. A failure costs only the copy: the alert goes on.
async fn keep_still(db: &Db, queue: &Path, incident_id: i64, camera: &str, at: i64, from: &Path) {
    let kept = async {
        let bytes = tokio::fs::metadata(from).await.map_err(|error| format!("can't read {}: {error}", from.display()))?.len();
        let still = NewStill::new(incident_id, camera, at, bytes as i64);
        let to = queue.join(&still.key);
        if let Some(folder) = to.parent() {
            tokio::fs::create_dir_all(folder).await.map_err(|error| format!("can't create {}: {error}", folder.display()))?;
        }
        tokio::fs::copy(from, &to).await.map_err(|error| format!("can't copy to {}: {error}", to.display()))?;
        let mut tx = db.begin().await.map_err(|error| error.to_string())?;
        incident_still::create(&mut tx, &still).await.map_err(|error| error.to_string())?;
        tx.commit().await.map_err(|error| error.to_string())?;
        Ok::<_, String>(still.key)
    };
    match kept.await {
        Ok(key) => tracing::info!(incident = incident_id, key, "The incident keeps a still"),
        Err(error) => tracing::error!(incident = incident_id, "Can't keep the still: {error}"),
    }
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
