use std::path::PathBuf;
use std::time::Duration;

use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::{now_ms, utc_stamp};

/// Copies the SQLite database to the bucket when the newest snapshot there is older than the interval, then lets
/// the oldest go past the count to keep. A copy off the server survives the loss of its disk.
pub struct SnapshotDatabase {
    db: Db,
    bucket: Bucket,
    data_dir: PathBuf,
    every_ms: i64,
    keep: usize,
}

/// The snapshot this run took, if it was due.
pub struct Snapshot {
    pub key: String,
    pub bytes: u64,
    pub dropped: usize,
}

/// Where the snapshots live in the bucket. The recordings' clean-up leaves this prefix alone.
const PREFIX: &str = "snapshots/";

impl SnapshotDatabase {
    pub fn new(db: Db, bucket: Bucket, data_dir: PathBuf, every_hours: f64, keep: u32) -> Self {
        Self { db, bucket, data_dir, every_ms: (every_hours * 3_600_000.0) as i64, keep: keep as usize }
    }

    /// How often the job should look: a quarter of the interval, from a second to ten minutes.
    pub fn check_every(&self) -> Duration {
        Duration::from_millis((self.every_ms / 4).clamp(1000, 600_000) as u64)
    }

    pub async fn run(&self) -> Result<Option<Snapshot>, AppError> {
        let now = now_ms();
        let mut snapshots: Vec<_> =
            self.bucket.list(PREFIX).await.map_err(AppError::Upstream)?.into_iter().filter(|object| object.key.ends_with(".db")).collect();
        if snapshots.iter().any(|object| now - object.modified_at < self.every_ms) {
            return Ok(None);
        }
        let copy = self.data_dir.join("sentinela.snapshot.db");
        let _ = tokio::fs::remove_file(&copy).await;
        self.db.snapshot_sqlite(&copy).await?;
        let key = format!("{PREFIX}sentinela-{}.db", utc_stamp(now));
        let uploaded = self.bucket.upload_file(&copy, &key).await;
        let _ = tokio::fs::remove_file(&copy).await;
        let bytes = uploaded.map_err(AppError::Upstream)?;

        // The names sort by time. The new one counts towards the ones to keep.
        snapshots.sort_by(|a, b| a.key.cmp(&b.key));
        let excess = (snapshots.len() + 1).saturating_sub(self.keep);
        for old in snapshots.iter().take(excess) {
            self.bucket.delete(&old.key).await.map_err(AppError::Upstream)?;
        }
        Ok(Some(Snapshot { key, bytes, dropped: excess.min(snapshots.len()) }))
    }
}
