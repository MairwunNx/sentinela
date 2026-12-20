use std::path::PathBuf;

use crate::entities::incident_still;
use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;

/// One still of an incident as a JPEG, from the bucket or from the upload queue while it waits.
pub struct ShowStill {
    db: Db,
    bucket: Option<Bucket>,
    queue: PathBuf,
}

impl ShowStill {
    pub fn new(db: Db, bucket: Option<Bucket>, queue: PathBuf) -> Self {
        Self { db, bucket, queue }
    }

    pub async fn run(&self, id: i64) -> Result<Vec<u8>, AppError> {
        let mut tx = self.db.begin().await?;
        let still = incident_still::find(&mut tx, id).await?;
        tx.commit().await?;
        let still = still.ok_or_else(|| AppError::NotFound(format!("no still {id}")))?;
        incident_still::read(&still, self.bucket.as_ref(), &self.queue).await.map_err(AppError::Upstream)
    }
}
