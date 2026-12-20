use std::sync::Arc;

use crate::entities::alarm_trigger;
use crate::entities::arming::{self, ArmingState, Command, Delays, Mode};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::event;
use crate::shared::infra::db::Db;
use crate::shared::infra::events::{Event, EventKind};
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
    signer: Arc<Signer>,
    /// The config's alarm triggers, while nobody chose others.
    default_triggers: Vec<EventKind>,
}

impl HandleEvent {
    pub fn new(
        db: Db,
        delays: Delays,
        metrics: Arc<Metrics>,
        outbox: Outbox,
        signer: Arc<Signer>,
        default_triggers: Vec<EventKind>,
    ) -> Self {
        Self { db, delays, metrics, outbox, signer, default_triggers }
    }

    pub async fn run(&self, event: Event) -> Result<(), AppError> {
        self.metrics.add_event(event.kind.as_str());
        let now = now_ms();
        let changed = self.intrude(&event, now).await?;
        let Some((from, to)) = changed else {
            tracing::info!(source = %event.source, kind = event.kind.as_str(), camera = event.camera.as_deref().unwrap_or("-"), "Event");
            return Ok(());
        };
        self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
        tracing::warn!(from = from.mode.as_str(), to = to.mode.as_str(), trigger = to.trigger.as_deref().unwrap_or("-"), "Intrusion");
        let place = match to.trigger.as_deref() {
            Some(place) => Text::new(place, place, place),
            None => Text::new("a camera", "una cámara", "камера"),
        };
        let seconds = self.delays.entry_ms / 1000;
        let (severity, title, body) = match to.mode {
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
        if to.pause_until.is_some_and(|until| now < until) {
            tracing::info!("Notifications are paused: {}", body.en);
            return Ok(());
        }
        let mut notification = Notification::new(severity, title, body, now);
        notification.incident = Some(arming::incident_key(to.since));
        notification.actions = arming::intrusion_buttons(&self.signer, now);
        // The still the source took, such as the people the person detector framed, goes with the alert.
        if let Some(path) = &event.picture {
            let bytes = tokio::fs::metadata(path).await.map(|meta| meta.len()).unwrap_or(0);
            tracing::info!(still = %path.display(), bytes, "The alert carries a still");
            notification.media.push(Media { kind: MediaKind::Photo, path: path.clone(), bytes, link: None });
        }
        self.outbox.post(notification);
        Ok(())
    }

    /// Keeps the event while guarded and moves the mode on an intrusion: the change, if any.
    async fn intrude(&self, event: &Event, now: i64) -> Result<Option<(ArmingState, ArmingState)>, AppError> {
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
            tx.commit().await?;
            return Ok(None);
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
        Ok(Some((state, next)))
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
