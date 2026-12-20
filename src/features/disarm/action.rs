use std::sync::Arc;

use crate::entities::arming::{self, ArmingState, Command, Delays};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::incident;
use crate::entities::session::{self, Role};
use crate::shared::infra::db::Db;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::streams::StreamControl;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::text::Text;
use crate::shared::lib::time::now_ms;

/// Turns the guard off from any mode, the alarm included, and stops the streams. The open incidents keep who
/// disarmed and when.
pub struct Disarm {
    db: Db,
    delays: Delays,
    streams: Arc<dyn StreamControl>,
    metrics: Arc<Metrics>,
}

impl Disarm {
    pub fn new(db: Db, delays: Delays, streams: Arc<dyn StreamControl>, metrics: Arc<Metrics>) -> Self {
        Self { db, delays, streams, metrics }
    }

    /// Only an admin disarms. With `incident`, a button under an intrusion's alert, only while that intrusion goes
    /// on: a press under an old alert never disarms a new guard. `who` is how others read who it was.
    pub async fn run(&self, actor: Actor, role: Role, who: &str, incident: Option<i64>) -> Result<ArmingState, AppError> {
        session::require_admin(role)?;
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        if let Some(since) = incident
            && !arming::incident_is_current(&state, audit::intrusion_start(&mut tx).await?, since)
        {
            return Err(AppError::Refused(over()));
        }
        let next = arming::next(&state, &Command::Disarm, now, &self.delays).map_err(AppError::Refused)?;
        let next =
            next.ok_or_else(|| AppError::Refused(Text::new("nothing to disarm", "nada que desactivar", "снимать с охраны нечего")))?;
        arming::update(&mut tx, &next).await?;
        let entry = AuditEntry {
            at: now,
            actor,
            action: "disarm",
            from_mode: Some(state.mode.as_str()),
            to_mode: Some(next.mode.as_str()),
            detail: Some(who.to_owned()),
        };
        audit::create(&mut tx, &entry).await?;
        for mut open in incident::open(&mut tx).await? {
            open.disarmed_at = Some(now);
            open.disarmed_by = Some(who.to_owned());
            incident::update(&mut tx, &open).await?;
        }
        tx.commit().await?;
        let (from, to) = (state, next);
        self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
        tracing::info!(actor = actor.as_str(), from = from.mode.as_str(), "Disarmed");
        self.streams.stop(false);
        Ok(to)
    }
}

/// Why a button under an old alert does nothing.
fn over() -> Text {
    Text::new("this alert is over", "este aviso ya terminó", "эта тревога уже закончилась")
}
