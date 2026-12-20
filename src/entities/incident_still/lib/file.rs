use std::path::Path;

use super::super::model::IncidentStill;
use crate::shared::infra::bucket::Bucket;

/// The still's JPEG: from the bucket once it went up, from the upload queue on the server's disk before that.
pub async fn read(still: &IncidentStill, bucket: Option<&Bucket>, queue: &Path) -> Result<Vec<u8>, String> {
    match (still.uploaded_at, bucket) {
        (Some(_), Some(bucket)) => bucket.get(&still.key).await,
        (Some(_), None) => Err(format!("{} is in a bucket that [storage] no longer names", still.key)),
        (None, _) => {
            let path = queue.join(&still.key);
            tokio::fs::read(&path).await.map_err(|error| format!("can't read {}: {error}", path.display()))
        }
    }
}
