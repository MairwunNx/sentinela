use std::sync::Arc;

use crate::entities::arming::{self, ArmingState, Command, Delays};
use crate::entities::audit::{self, Actor, AuditEntry};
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

    pub fn run(&self, actor: Actor) -> Result<ArmingState, AppError> {
        let now = now_ms();
        let (from, to) = self.db.run(|connection| {
            let state = arming::read(connection)?;
            let next = arming::next(&state, &Command::Arm, now, &self.delays).map_err(|why| AppError::Conflict(why.into()))?;
            let next = next.ok_or_else(|| AppError::Conflict("nothing to arm".into()))?;
            arming::update(connection, &next)?;
            let entry = AuditEntry {
                at: now,
                actor,
                action: "arm",
                from_mode: Some(state.mode.as_str()),
                to_mode: Some(next.mode.as_str()),
                detail: None,
            };
            audit::create(connection, &entry)?;
            Ok::<_, AppError>((state, next))
        })?;
        self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
        tracing::info!(actor = actor.as_str(), mode = to.mode.as_str(), "Armed");
        self.streams.start();
        Ok(to)
    }
}
