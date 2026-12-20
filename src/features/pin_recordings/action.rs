use super::db::queries;
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// An incident keeps the minute before it and the minute after it too.
const MARGIN_MS: i64 = 60_000;

/// Holds the recordings of a span, with a minute on each side, for `storage.incident_retention_days`: neither
/// the ring buffer nor the budget deletes them until then. Incidents (TASK-13) call it as they open and close;
/// `/local/recordings/pin` calls it by hand.
pub struct PinRecordings {
    db: Db,
    retention_ms: i64,
}

impl PinRecordings {
    pub fn new(db: Db, retention_ms: i64) -> Self {
        Self { db, retention_ms }
    }

    /// The number of segments it held.
    pub async fn run(&self, from: i64, to: i64, camera: Option<&str>, actor: Actor) -> Result<u64, AppError> {
        if to < from {
            return Err(AppError::InvalidInput("to: must not come before from".into()));
        }
        let now = now_ms();
        let until = now + self.retention_ms;
        let (from, to) = (from - MARGIN_MS, to + MARGIN_MS);
        let mut tx = self.db.begin().await?;
        let pinned = match camera {
            Some(camera) => queries::pin_camera(&mut tx, camera, from, to, until).await?,
            None => queries::pin(&mut tx, from, to, until).await?,
        };
        let detail = Some(format!("{}{from}–{to}, {pinned} segments", camera.map(|camera| format!("{camera} ")).unwrap_or_default()));
        audit::create(&mut tx, &AuditEntry { at: now, actor, action: "pin", from_mode: None, to_mode: None, detail }).await?;
        tx.commit().await?;
        Ok(pinned)
    }
}
