use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::super::model::Segment;
use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::remux::Remux;
use crate::shared::lib::crypto::{random_token, sha256_hex};

/// The largest clip: what Telegram takes from a bot.
pub const MAX_CLIP_BYTES: i64 = 50_000_000;

/// Why a clip can't be cut.
pub enum ClipError {
    /// Nothing to cut, or a segment gone: a 404 for a person.
    Missing(String),
    /// A segment changed since it was recorded.
    Tampered(String),
    /// The span is too large even on the substream.
    TooLarge,
    /// The disk, the bucket, or FFmpeg failed.
    Failed(String),
}

/// Joins recorded segments into one MP4 that any player opens: the segments as they are, put into a plain MP4 with
/// its index in front, never encoded again. Each segment must match the SHA-256 in the index.
#[derive(Clone)]
pub struct Clipper {
    bucket: Option<Bucket>,
    queue: PathBuf,
    scratch: PathBuf,
    remux: Arc<Remux>,
}

/// A clip: its MP4 and the span its segments cover.
pub struct Cut {
    pub bytes: Vec<u8>,
    pub from: i64,
    pub to: i64,
}

impl Clipper {
    pub fn new(bucket: Option<Bucket>, queue: PathBuf, scratch: PathBuf, remux: Arc<Remux>) -> Self {
        Self { bucket, queue, scratch, remux }
    }

    /// One stream's segments, in order. A reconnection brings a new init: the clip keeps to the first one's segments.
    pub async fn cut(&self, segments: &[Segment]) -> Result<Cut, ClipError> {
        let Some(first) = segments.first() else { return Err(ClipError::Missing("no recording in that span".into())) };
        let init = first.init_path.clone().ok_or_else(|| ClipError::Missing("the recording has no init".into()))?;
        let segments: Vec<&Segment> = segments.iter().take_while(|segment| segment.init_path.as_deref() == Some(init.as_str())).collect();
        if segments.iter().map(|segment| segment.bytes).sum::<i64>() > MAX_CLIP_BYTES {
            return Err(ClipError::TooLarge);
        }
        let mut joined = self.read(&init).await?;
        for segment in &segments {
            let bytes = self.read(&segment.path).await?;
            if sha256_hex(&bytes) != segment.sha256 {
                tracing::error!(path = segment.path, "A segment doesn't match its SHA-256");
                return Err(ClipError::Tampered(format!("{} doesn't match its SHA-256 in the index", segment.path)));
            }
            joined.extend(bytes);
        }
        Ok(Cut {
            bytes: self.remux(&joined).await?,
            from: segments.first().map_or(0, |segment| segment.started_at),
            to: segments.last().map_or(0, |segment| segment.started_at + segment.duration_ms),
        })
    }

    /// A segment or an init from the upload queue, or from the bucket once it went there: for a clip, and for the
    /// archive's player piece by piece.
    pub async fn read(&self, key: &str) -> Result<Vec<u8>, ClipError> {
        if let Ok(bytes) = tokio::fs::read(self.queue.join(key)).await {
            return Ok(bytes);
        }
        let bucket =
            self.bucket.as_ref().ok_or_else(|| ClipError::Missing(format!("{key} is gone from the queue, and there's no bucket")))?;
        bucket.get(key).await.map_err(ClipError::Failed)
    }

    async fn remux(&self, joined: &[u8]) -> Result<Vec<u8>, ClipError> {
        tokio::fs::create_dir_all(&self.scratch)
            .await
            .map_err(|error| ClipError::Failed(format!("can't create the clips' folder: {error}")))?;
        let name = random_token(12);
        let input = self.scratch.join(format!("{name}.fmp4"));
        let output = self.scratch.join(format!("{name}.mp4"));
        let result = async {
            tokio::fs::write(&input, joined).await.map_err(|error| format!("can't write {}: {error}", input.display()))?;
            self.remux.faststart(&input, &output).await?;
            tokio::fs::read(&output).await.map_err(|error| format!("can't read {}: {error}", output.display()))
        }
        .await;
        remove(&input).await;
        remove(&output).await;
        result.map_err(ClipError::Failed)
    }
}

/// The bytes of segments together.
pub fn total(segments: &[Segment]) -> i64 {
    segments.iter().map(|segment| segment.bytes).sum()
}

async fn remove(file: &Path) {
    let _ = tokio::fs::remove_file(file).await;
}
