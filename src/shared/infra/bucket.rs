//! The S3-compatible bucket of `[storage]`: Cloudflare R2, MinIO, AWS S3. The port for anything that leaves the
//! server as a file: the database's snapshots and the recordings.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use object_store::aws::{AmazonS3, AmazonS3Builder};
use object_store::buffered::BufWriter;
use object_store::path::Path as Key;
use object_store::{BackoffConfig, ObjectStore, ObjectStoreExt, RetryConfig};
use tokio::io::AsyncWriteExt;

use super::config::Storage;

/// One object in the bucket.
#[derive(Debug, Clone)]
pub struct Object {
    pub key: String,
    /// Milliseconds since the Unix epoch.
    pub modified_at: i64,
}

#[derive(Clone)]
pub struct Bucket {
    store: Arc<AmazonS3>,
}

impl Bucket {
    /// The bucket, or none until `[storage]` has the endpoint, the bucket, and both keys.
    pub fn from_config(storage: &Storage) -> Result<Option<Self>, String> {
        let (Some(endpoint), Some(bucket), Some(key_id), Some(secret)) =
            (&storage.endpoint, &storage.bucket, &storage.access_key_id, &storage.secret_access_key)
        else {
            return Ok(None);
        };
        let store = AmazonS3Builder::new()
            .with_endpoint(endpoint)
            .with_bucket_name(bucket)
            .with_region(&storage.region)
            .with_access_key_id(key_id.expose())
            .with_secret_access_key(secret.expose())
            .with_allow_http(endpoint.starts_with("http://"))
            // A few quick retries: a bucket that stays down is the caller's news, and its queue waits on disk.
            .with_retry(RetryConfig { backoff: BackoffConfig::default(), max_retries: 3, retry_timeout: Duration::from_secs(20) })
            .build()
            .map_err(|error| format!("storage: {error}"))?;
        Ok(Some(Self { store: Arc::new(store) }))
    }

    /// Streams a file to `key` in parts, so a large file never sits in memory whole.
    pub async fn upload_file(&self, from: &Path, key: &str) -> Result<u64, String> {
        let mut file = tokio::fs::File::open(from).await.map_err(|error| format!("can't read {}: {error}", from.display()))?;
        let mut writer = BufWriter::new(self.store.clone(), Key::from(key));
        let bytes = tokio::io::copy(&mut file, &mut writer).await.map_err(|error| format!("can't upload {key}: {error}"))?;
        writer.shutdown().await.map_err(|error| format!("can't upload {key}: {error}"))?;
        Ok(bytes)
    }

    /// Reads an object whole: a segment of a few megabytes at most.
    pub async fn get(&self, key: &str) -> Result<Vec<u8>, String> {
        let read = self.store.get(&Key::from(key)).await.map_err(|error| format!("can't read {key}: {error}"))?;
        let bytes = read.bytes().await.map_err(|error| format!("can't read {key}: {error}"))?;
        Ok(bytes.to_vec())
    }

    /// The objects right under `prefix`, such as `snapshots/`.
    pub async fn list(&self, prefix: &str) -> Result<Vec<Object>, String> {
        let listed =
            self.store.list_with_delimiter(Some(&Key::from(prefix))).await.map_err(|error| format!("can't list {prefix}: {error}"))?;
        Ok(listed
            .objects
            .into_iter()
            .map(|meta| Object { key: meta.location.to_string(), modified_at: meta.last_modified.timestamp_millis() })
            .collect())
    }

    pub async fn delete(&self, key: &str) -> Result<(), String> {
        self.store.delete(&Key::from(key)).await.map_err(|error| format!("can't delete {key}: {error}"))
    }
}
