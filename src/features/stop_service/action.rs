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

    pub async fn run(&self) -> Result<(), AppError> {
        self.streams.stop(true);
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        service_state::upsert(&mut tx, "stopped_at", &now.to_string()).await?;
        let entry =
            AuditEntry { at: now, actor: Actor::System, action: "stop", from_mode: Some(state.mode.as_str()), to_mode: None, detail: None };
        audit::create(&mut tx, &entry).await?;
        tx.commit().await?;
        self.db.close().await;
        Ok(())
    }
}
