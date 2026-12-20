use std::path::PathBuf;

use futures_util::future::join_all;

use super::db::queries;
use crate::entities::incident_still::{self, IncidentStill};
use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;

/// The stills an intrusion kept, each with its JPEG, for a button under its alert. A still the bucket doesn't give
/// is left out, and the log tells why.
pub struct SendIncidentStills {
    db: Db,
    bucket: Option<Bucket>,
    queue: PathBuf,
}

impl SendIncidentStills {
    pub fn new(db: Db, bucket: Option<Bucket>, queue: PathBuf) -> Self {
        Self { db, bucket, queue }
    }

    /// `since`: when the intrusion began, as its alert's buttons name it.
    pub async fn run(&self, since: i64) -> Result<Vec<(IncidentStill, Vec<u8>)>, AppError> {
        let mut tx = self.db.begin().await?;
        let stills = queries::of_intrusion(&mut tx, since).await?;
        tx.commit().await?;
        let read = join_all(stills.iter().map(|still| incident_still::read(still, self.bucket.as_ref(), &self.queue))).await;
        Ok(stills
            .into_iter()
            .zip(read)
            .filter_map(|(still, jpeg)| match jpeg {
                Ok(jpeg) => Some((still, jpeg)),
                Err(error) => {
                    tracing::warn!(key = still.key, "A still is out of reach: {error}");
                    None
                }
            })
            .collect())
    }
}
