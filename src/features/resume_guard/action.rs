use std::sync::Arc;

use crate::entities::arming::{self, ArmingState};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::service_state;
use crate::shared::infra::db::Db;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{Notification, Notifier};
use crate::shared::infra::streams::StreamControl;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// At start: takes the mode back from the database, starts the streams when the home is guarded, and after an
/// update tells the owner the version changed and the guard held.
pub struct ResumeGuard {
    db: Db,
    version: &'static str,
    streams: Arc<dyn StreamControl>,
    metrics: Arc<Metrics>,
    notifier: Arc<dyn Notifier>,
}

pub struct Resumed {
    pub state: ArmingState,
    pub previous_version: Option<String>,
    /// False when the last run ended without a clean stop: a crash, a kill, a power cut.
    pub clean_stop: bool,
}

impl ResumeGuard {
    pub fn new(db: Db, version: &'static str, streams: Arc<dyn StreamControl>, metrics: Arc<Metrics>, notifier: Arc<dyn Notifier>) -> Self {
        Self { db, version, streams, metrics, notifier }
    }

    pub fn run(&self) -> Result<Resumed, AppError> {
        let now = now_ms();
        let resumed = self.db.run(|connection| {
            let state = arming::read(connection)?;
            let previous_version = service_state::read(connection, "version")?;
            let first_run = previous_version.is_none();
            let clean_stop = first_run || service_state::read(connection, "stopped_at")?.is_some();
            service_state::upsert(connection, "version", self.version)?;
            service_state::delete(connection, "stopped_at")?;
            let detail = match &previous_version {
                Some(previous) if previous != self.version => format!("version {previous} → {}", self.version),
                _ => format!("version {}", self.version),
            };
            let detail = if clean_stop { detail } else { format!("{detail}, the last run didn't stop cleanly") };
            let entry = AuditEntry {
                at: now,
                actor: Actor::System,
                action: "start",
                from_mode: None,
                to_mode: Some(state.mode.as_str()),
                detail: Some(detail),
            };
            audit::create(connection, &entry)?;
            Ok::<_, AppError>(Resumed { state, previous_version, clean_stop })
        })?;
        self.metrics.set_mode(resumed.state.mode.as_str());
        if resumed.state.mode.guards() {
            self.streams.start();
        }
        if let Some(previous) = resumed.previous_version.as_deref().filter(|previous| *previous != self.version) {
            let guard = if resumed.state.mode.guards() { "the guard held" } else { "the guard is off" };
            let text = format!("Sentinela {previous} → {}: {guard}, mode {}.", self.version, resumed.state.mode.as_str());
            self.notifier.send(Notification { text, urgent: false });
        }
        Ok(resumed)
    }
}
