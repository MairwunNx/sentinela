use std::sync::Arc;

use crate::entities::arming::{self, ArmingState, Command, Delays, Mode};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::shared::infra::db::Db;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{Notification, Notifier};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// Lets time pass: the exit delay ends in `ARMED`, the entry delay in `ALARM`, a pause ends. Also right after a
/// start, for delays that ran out while the service was down.
pub struct AdvanceMode {
    db: Db,
    delays: Delays,
    metrics: Arc<Metrics>,
    notifier: Arc<dyn Notifier>,
}

impl AdvanceMode {
    pub fn new(db: Db, delays: Delays, metrics: Arc<Metrics>, notifier: Arc<dyn Notifier>) -> Self {
        Self { db, delays, metrics, notifier }
    }

    pub fn run(&self) -> Result<Option<ArmingState>, AppError> {
        let now = now_ms();
        let changed = self.db.run(|connection| {
            let mut state = arming::read(connection)?;
            if state.pause_until.is_some_and(|until| now >= until) {
                state.pause_until = None;
                arming::update(connection, &state)?;
                let entry = AuditEntry {
                    at: now,
                    actor: Actor::System,
                    action: "resume",
                    from_mode: None,
                    to_mode: None,
                    detail: Some("the pause is over".into()),
                };
                audit::create(connection, &entry)?;
            }
            let Some(next) = arming::next(&state, &Command::Tick, now, &self.delays).ok().flatten() else { return Ok::<_, AppError>(None) };
            arming::update(connection, &next)?;
            let action = if state.mode == Mode::Arming { "exit-delay-over" } else { "entry-delay-over" };
            let entry = AuditEntry {
                at: now,
                actor: Actor::System,
                action,
                from_mode: Some(state.mode.as_str()),
                to_mode: Some(next.mode.as_str()),
                detail: next.trigger.clone(),
            };
            audit::create(connection, &entry)?;
            Ok(Some((state, next)))
        })?;
        let Some((from, to)) = changed else { return Ok(None) };
        self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
        tracing::info!(from = from.mode.as_str(), to = to.mode.as_str(), "The delay is over");
        let text = match to.mode {
            Mode::Armed => "The guard is on.".to_owned(),
            Mode::Alarm => format!("ALARM: nobody disarmed in time ({}).", to.trigger.as_deref().unwrap_or("entry")),
            _ => return Ok(Some(to)),
        };
        if to.pause_until.is_some_and(|until| now < until) {
            tracing::info!("Notifications are paused: {text}");
        } else {
            self.notifier.send(Notification { text, urgent: to.mode == Mode::Alarm });
        }
        Ok(Some(to))
    }
}
