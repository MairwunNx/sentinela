use std::sync::Arc;

use crate::entities::arming;
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::service_state;
use crate::shared::infra::db::Db;
use crate::shared::infra::streams::StreamControl;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// At SIGTERM: closes the current segments and marks the stop as clean, so the next start knows it was our own
/// restart and not a lost link. The mode itself is saved at every change and stays as it is.
pub struct StopService {
    db: Db,
    streams: Arc<dyn StreamControl>,
}

impl StopService {
    pub fn new(db: Db, streams: Arc<dyn StreamControl>) -> Self {
        Self { db, streams }
    }

    pub fn run(&self) -> Result<(), AppError> {
        self.streams.stop(true);
        let now = now_ms();
        self.db.run(|connection| {
            let state = arming::read(connection)?;
            service_state::upsert(connection, "stopped_at", &now.to_string())?;
            let entry = AuditEntry {
                at: now,
                actor: Actor::System,
                action: "stop",
                from_mode: Some(state.mode.as_str()),
                to_mode: None,
                detail: None,
            };
            audit::create(connection, &entry)?;
            Ok::<_, AppError>(())
        })
    }
}
