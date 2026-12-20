use std::sync::Arc;

use crate::entities::arming::{self, ArmingState, Command, Delays, Mode};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::shared::infra::db::Db;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{Notification, Outbox, Severity, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::sign::Signer;
use crate::shared::lib::time::now_ms;

/// Lets time pass: the exit delay ends in `ARMED`, the entry delay in `ALARM`, a pause ends. Also right after a
/// start, for delays that ran out while the service was down.
pub struct AdvanceMode {
    db: Db,
    delays: Delays,
    metrics: Arc<Metrics>,
    outbox: Outbox,
    signer: Arc<Signer>,
    /// The cameras that turn: their arrows go under an alarm they saw.
    turning: Vec<String>,
}

impl AdvanceMode {
    pub fn new(db: Db, delays: Delays, metrics: Arc<Metrics>, outbox: Outbox, signer: Arc<Signer>, turning: Vec<String>) -> Self {
        Self { db, delays, metrics, outbox, signer, turning }
    }

    pub async fn run(&self) -> Result<Option<ArmingState>, AppError> {
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let mut state = arming::read(&mut tx).await?;
        if state.pause_until.is_some_and(|until| now >= until) {
            state.pause_until = None;
            arming::update(&mut tx, &state).await?;
            let entry = AuditEntry {
                at: now,
                actor: Actor::System,
                action: "resume",
                from_mode: None,
                to_mode: None,
                detail: Some("the pause is over".into()),
            };
            audit::create(&mut tx, &entry).await?;
        }
        let Some(next) = arming::next(&state, &Command::Tick, now, &self.delays).ok().flatten() else {
            tx.commit().await?;
            return Ok(None);
        };
        arming::update(&mut tx, &next).await?;
        let action = if state.mode == Mode::Arming { "exit-delay-over" } else { "entry-delay-over" };
        let entry = AuditEntry {
            at: now,
            actor: Actor::System,
            action,
            from_mode: Some(state.mode.as_str()),
            to_mode: Some(next.mode.as_str()),
            detail: next.trigger.clone(),
        };
        audit::create(&mut tx, &entry).await?;
        tx.commit().await?;
        let (from, to) = (state, next);
        self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
        tracing::info!(from = from.mode.as_str(), to = to.mode.as_str(), "The delay is over");
        let notification = match to.mode {
            Mode::Armed => Notification::new(
                Severity::Info,
                Text::new("The guard is on", "La vigilancia está activada", "Охрана включена"),
                Text::new(
                    "The exit delay is over: Sentinela watches the cameras.",
                    "El tiempo de salida terminó: Sentinela vigila las cámaras.",
                    "Время на выход истекло: Sentinela следит за камерами.",
                ),
                now,
            ),
            Mode::Alarm => {
                let place = to.trigger.as_deref().unwrap_or("entry");
                let mut notification = Notification::new(
                    Severity::Critical,
                    Text::new("Alarm", "Alarma", "Тревога"),
                    Text::new(
                        format!("Nobody disarmed in time ({place})."),
                        format!("Nadie desactivó la vigilancia a tiempo ({place})."),
                        format!("Никто не снял охрану вовремя ({place})."),
                    ),
                    now,
                );
                // The entry delay's alert turns into the alarm: the same incident.
                notification.incident = Some(arming::incident_key(from.since));
                notification.actions = arming::intrusion_buttons(&self.signer, now, from.since, true, to.trigger.as_deref(), &self.turning);
                notification
            }
            _ => return Ok(Some(to)),
        };
        if to.pause_until.is_some_and(|until| now < until) {
            tracing::info!("Notifications are paused: {}", notification.body.en);
        } else {
            self.outbox.post(notification);
        }
        Ok(Some(to))
    }
}
