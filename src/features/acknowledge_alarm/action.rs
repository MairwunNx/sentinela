use std::sync::Arc;

use crate::entities::alarm_ack::{self, AlarmAck};
use crate::entities::arming::{self, Mode};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::incident;
use crate::shared::infra::db::Db;
use crate::shared::infra::notify::{Notification, Outbox, Severity, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::sign::Signer;
use crate::shared::lib::time::now_ms;

/// “I've got it” under an alarm, from anyone listed. The first press stops the alarm's repeat for everyone and
/// rewrites the alarm's message with who took it, and the incident keeps who and when. A later press, or one under an alarm that ended, changes nothing.
pub struct AcknowledgeAlarm {
    db: Db,
    outbox: Outbox,
    signer: Arc<Signer>,
    /// The cameras that turn: their arrows stay under the alarm they saw.
    turning: Vec<String>,
}

/// What the press did.
pub enum Acknowledged {
    /// The first: this person took the alarm.
    Now,
    /// Someone took it before.
    Already(AlarmAck),
}

impl AcknowledgeAlarm {
    pub fn new(db: Db, outbox: Outbox, signer: Arc<Signer>, turning: Vec<String>) -> Self {
        Self { db, outbox, signer, turning }
    }

    /// `since` names the alarm: when its intrusion began. `name` is how others read who pressed.
    pub async fn run(&self, actor: Actor, user_id: &str, name: &str, since: i64) -> Result<Acknowledged, AppError> {
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        if let Some(ack) = alarm_ack::read(&mut tx, since).await? {
            tx.commit().await?;
            return Ok(Acknowledged::Already(ack));
        }
        let state = arming::read(&mut tx).await?;
        let started = audit::intrusion_start(&mut tx).await?;
        if state.mode != Mode::Alarm || !arming::incident_is_current(&state, started, since) {
            tx.commit().await?;
            return Err(AppError::Refused(Text::new("this alarm is over", "esta alarma ya terminó", "эта тревога уже закончилась")));
        }
        let ack = AlarmAck { since, at: now, user_id: user_id.to_owned(), name: name.to_owned() };
        if let Err(error) = alarm_ack::create(&mut tx, &ack).await {
            // Two people pressed at once: the other one took it.
            drop(tx);
            let mut tx = self.db.begin().await?;
            let taken = alarm_ack::read(&mut tx, since).await?;
            tx.commit().await?;
            return taken.map(Acknowledged::Already).ok_or(AppError::Db(error));
        }
        audit::create(
            &mut tx,
            &AuditEntry {
                at: now,
                actor,
                action: "ack",
                from_mode: Some(state.mode.as_str()),
                to_mode: None,
                detail: Some(format!("user {user_id} {name}")),
            },
        )
        .await?;
        if let Some(mut taken) = incident::of_intrusion(&mut tx, since).await? {
            taken.acked_at = Some(now);
            taken.acked_by = Some(name.to_owned());
            incident::update(&mut tx, &taken).await?;
        }
        tx.commit().await?;
        tracing::info!(actor = actor.as_str(), user_id, name, "Alarm acknowledged");
        let mut notification = Notification::new(
            Severity::Critical,
            Text::new("Alarm – acknowledged", "Alarma – recibida", "Тревога — принята"),
            Text::new(
                format!("Taken by {name} at {}. The repeats stopped.", clock(now)),
                format!("La recibió {name} a las {}. Las repeticiones pararon.", clock(now)),
                format!("Принято: {name} в {}. Повторы остановлены.", clock(now)),
            ),
            now,
        );
        notification.incident = Some(arming::incident_key(since));
        notification.actions = arming::intrusion_buttons(&self.signer, now, since, false, state.trigger.as_deref(), &self.turning);
        self.outbox.post(notification);
        Ok(Acknowledged::Now)
    }
}

/// `HH:MM` in UTC.
fn clock(at: i64) -> String {
    let minutes = at.div_euclid(60_000).rem_euclid(24 * 60);
    format!("{:02}:{:02} UTC", minutes / 60, minutes % 60)
}
