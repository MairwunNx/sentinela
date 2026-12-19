use std::sync::Arc;

use crate::entities::alarm_trigger;
use crate::entities::arming::{self, ArmingState, Command, Delays, Mode};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::event;
use crate::shared::infra::db::Db;
use crate::shared::infra::events::{Event, EventKind};
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{Notification, Notifier};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// Takes one event from any source: counts it, and while guarded keeps it and lets an alarm trigger move the mode.
/// Disarmed, the event reaches only the log.
pub struct HandleEvent {
    db: Db,
    delays: Delays,
    metrics: Arc<Metrics>,
    notifier: Arc<dyn Notifier>,
    /// The config's alarm triggers, while nobody chose others.
    default_triggers: Vec<EventKind>,
}

impl HandleEvent {
    pub fn new(db: Db, delays: Delays, metrics: Arc<Metrics>, notifier: Arc<dyn Notifier>, default_triggers: Vec<EventKind>) -> Self {
        Self { db, delays, metrics, notifier, default_triggers }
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
        let place = to.trigger.as_deref().unwrap_or("a camera");
        let text = match to.mode {
            Mode::EntryDelay => format!("Someone came in ({place}). Disarm within {} s, or the alarm starts.", self.delays.entry_ms / 1000),
            Mode::Alarm => format!("ALARM: {} ({place}).", event.kind.as_str()),
            _ => return Ok(()),
        };
        if to.pause_until.is_some_and(|until| now < until) {
            tracing::info!("Notifications are paused: {text}");
        } else {
            self.notifier.send(Notification { text, urgent: to.mode == Mode::Alarm });
        }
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
