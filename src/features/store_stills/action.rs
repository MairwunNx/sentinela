use std::path::{Path, PathBuf};

use tokio::sync::Mutex;

use super::db::queries;
use crate::entities::incident_still::{self, IncidentStill};
use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// Stills a pass takes at once.
const BATCH: i64 = 200;

/// What one pass did.
#[derive(Debug, Default)]
pub struct Stored {
    pub uploaded: u64,
    pub expired: u64,
}

/// Moves the incidents' stills off the server and lets them go with the incident's recordings: uploads the waiting
/// ones to the bucket, and deletes those of incidents closed longer ago than `storage.incident_retention_days`, from
/// the bucket or the queue. Without a bucket the stills stay in the queue for as long.
pub struct StoreStills {
    db: Db,
    bucket: Option<Bucket>,
    queue: PathBuf,
    retention_ms: i64,
    /// Whether the last upload failed, so the log tells of a failure and of the way back once each.
    failing: Mutex<bool>,
}

impl StoreStills {
    pub fn new(db: Db, bucket: Option<Bucket>, queue: PathBuf, retention_ms: i64) -> Self {
        Self { db, bucket, queue, retention_ms, failing: Mutex::new(false) }
    }

    pub async fn run(&self) -> Result<Stored, AppError> {
        let mut stored = Stored::default();
        let failure = self.upload(&mut stored).await?;
        let mut failing = self.failing.lock().await;
        match &failure {
            Some(error) if !*failing => tracing::warn!("Stills wait on the server: {error}"),
            None if *failing => tracing::info!("Stills go up to the bucket again"),
            _ => {}
        }
        *failing = failure.is_some();
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let expired = queries::expired(&mut tx, now - self.retention_ms, BATCH).await?;
        tx.commit().await?;
        for still in &expired {
            if self.delete(still, *failing).await? {
                stored.expired += 1;
            }
        }
        Ok(stored)
    }

    /// Uploads the waiting stills, the oldest first, until the bucket fails: the failure, if any.
    async fn upload(&self, stored: &mut Stored) -> Result<Option<String>, AppError> {
        let Some(bucket) = &self.bucket else { return Ok(None) };
        let mut tx = self.db.begin().await?;
        let waiting = queries::waiting(&mut tx, BATCH).await?;
        tx.commit().await?;
        for still in &waiting {
            let file = self.queue.join(&still.key);
            if !tokio::fs::try_exists(&file).await.unwrap_or(false) {
                tracing::error!(key = still.key, "A waiting still's file is gone: its row goes too");
                self.forget(still.id).await?;
                continue;
            }
            if let Err(error) = bucket.upload_file(&file, &still.key).await {
                return Ok(Some(error));
            }
            let mut tx = self.db.begin().await?;
            incident_still::set_uploaded(&mut tx, still.id, now_ms()).await?;
            tx.commit().await?;
            remove(&file).await;
            stored.uploaded += 1;
        }
        Ok(None)
    }

    /// Deletes a still from the bucket or the queue, then its row. False when the bucket is down or refused: the
    /// still stays for a later pass.
    async fn delete(&self, still: &IncidentStill, failing: bool) -> Result<bool, AppError> {
        if still.uploaded_at.is_some() {
            let Some(bucket) = &self.bucket else { return Ok(false) };
            if failing {
                return Ok(false);
            }
            if let Err(error) = bucket.delete(&still.key).await {
                tracing::warn!("Can't delete a still from the bucket yet: {error}");
                return Ok(false);
            }
        } else {
            remove(&self.queue.join(&still.key)).await;
        }
        self.forget(still.id).await?;
        Ok(true)
    }

    async fn forget(&self, id: i64) -> Result<(), AppError> {
        let mut tx = self.db.begin().await?;
        incident_still::delete(&mut tx, id).await?;
        tx.commit().await?;
        Ok(())
    }
}

/// Removes a still's file, then its incident's folder once it's empty.
async fn remove(file: &Path) {
    if let Err(error) = tokio::fs::remove_file(file).await
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!("Can't remove {}: {error}", file.display());
    }
    if let Some(folder) = file.parent() {
        // Fails while other stills of the incident wait in it, which is fine.
        let _ = tokio::fs::remove_dir(folder).await;
    }
}
