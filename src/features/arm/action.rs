use std::sync::Arc;

use crate::entities::arming::{self, ArmingState, Command, Delays};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::session::{self, Role};
use crate::shared::infra::db::Db;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::streams::StreamControl;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// Turns the guard on: the exit delay starts, and the streams with it.
pub struct Arm {
    db: Db,
    delays: Delays,
    streams: Arc<dyn StreamControl>,
    metrics: Arc<Metrics>,
}

impl Arm {
    pub fn new(db: Db, delays: Delays, streams: Arc<dyn StreamControl>, metrics: Arc<Metrics>) -> Self {
        Self { db, delays, streams, metrics }
    }

    /// Only an admin arms.
    pub async fn run(&self, actor: Actor, role: Role) -> Result<ArmingState, AppError> {
        session::require_admin(role)?;
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        let next = arming::next(&state, &Command::Arm, now, &self.delays).map_err(|why| AppError::Conflict(why.into()))?;
        let next = next.ok_or_else(|| AppError::Conflict("nothing to arm".into()))?;
        arming::update(&mut tx, &next).await?;
        let entry = AuditEntry {
            at: now,
            actor,
            action: "arm",
            from_mode: Some(state.mode.as_str()),
            to_mode: Some(next.mode.as_str()),
            detail: None,
        };
        audit::create(&mut tx, &entry).await?;
        tx.commit().await?;
        let (from, to) = (state, next);
        self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
        tracing::info!(actor = actor.as_str(), mode = to.mode.as_str(), "Armed");
        self.streams.start();
        Ok(to)
    }
}
