use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::db::queries;
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::camera::Camera;
use crate::entities::segment::{Segment, Stream};
use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::db::Db;
use crate::shared::infra::remux::Remux;
use crate::shared::lib::crypto::{random_token, sha256_hex};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// The largest clip: what Telegram takes from a bot.
pub const MAX_CLIP_BYTES: i64 = 50_000_000;
/// The longest span one clip may ask for.
const MAX_SPAN_MS: i64 = 3_600_000;

/// A clip ready to hand out.
pub struct Clip {
    pub bytes: Vec<u8>,
    pub stream: Stream,
    pub from: i64,
    pub to: i64,
}

/// Cuts a span of a camera's recordings into one MP4 that any player opens: the segments as they are, put into a
/// plain MP4 with its index in front, never encoded again. Each segment must match the SHA-256 in the index. The main stream when it fits in 50 MB, the substream
/// when it doesn't. The journal notes who took it.
pub struct ExportClip {
    db: Db,
    cameras: Vec<Camera>,
    bucket: Option<Bucket>,
    queue: PathBuf,
    scratch: PathBuf,
    remux: Arc<Remux>,
}

impl ExportClip {
    pub fn new(db: Db, cameras: Vec<Camera>, bucket: Option<Bucket>, queue: PathBuf, scratch: PathBuf, remux: Arc<Remux>) -> Self {
        Self { db, cameras, bucket, queue, scratch, remux }
    }

    /// `user` is who asked on that channel: a Telegram ID for the bot and the web app.
    pub async fn run(&self, actor: Actor, user: &str, camera: &str, from: i64, to: i64) -> Result<Clip, AppError> {
        if !self.cameras.iter().any(|known| known.name == camera) {
            return Err(AppError::NotFound(format!("no camera {camera}")));
        }
        if to <= from || to - from > MAX_SPAN_MS {
            return Err(AppError::InvalidInput("from and to: a span of up to an hour, from before to".into()));
        }
        let mut tx = self.db.begin().await?;
        let main = queries::of_stream(&mut tx, camera, Stream::Main, from, to).await?;
        let (stream, segments) = if !main.is_empty() && total(&main) <= MAX_CLIP_BYTES {
            (Stream::Main, main)
        } else {
            (Stream::Sub, queries::of_stream(&mut tx, camera, Stream::Sub, from, to).await?)
        };
        let detail = Some(format!("{camera} {} {from}–{to}, user {user}", stream.as_str()));
        audit::create(&mut tx, &AuditEntry { at: now_ms(), actor, action: "clip", from_mode: None, to_mode: None, detail }).await?;
        tx.commit().await?;

        // A reconnection brings a new init: the clip keeps to the first one's segments.
        let Some(first) = segments.first() else { return Err(AppError::NotFound(format!("no recording of {camera} in that span"))) };
        let init = first.init_path.clone().ok_or_else(|| AppError::NotFound("the recording has no init".into()))?;
        let segments: Vec<&Segment> = segments.iter().take_while(|segment| segment.init_path.as_deref() == Some(init.as_str())).collect();
        if segments.iter().map(|segment| segment.bytes).sum::<i64>() > MAX_CLIP_BYTES {
            return Err(AppError::InvalidInput(format!(
                "the span takes more than {} MB even on the substream: ask a shorter one",
                MAX_CLIP_BYTES / 1_000_000
            )));
        }

        let mut joined = self.read(&init).await?;
        for segment in &segments {
            let bytes = self.read(&segment.path).await?;
            // The index keeps each segment's SHA-256: a clip never carries a segment changed since it was recorded.
            if sha256_hex(&bytes) != segment.sha256 {
                tracing::error!(path = segment.path, "A segment doesn't match its SHA-256");
                return Err(AppError::Conflict(format!("{} doesn't match its SHA-256 in the index", segment.path)));
            }
            joined.extend(bytes);
        }
        let clip = Clip {
            bytes: self.remux(&joined).await?,
            stream,
            from: segments.first().map_or(from, |segment| segment.started_at),
            to: segments.last().map_or(to, |segment| segment.started_at + segment.duration_ms),
        };
        tracing::info!(camera, stream = stream.as_str(), bytes = clip.bytes.len(), actor = actor.as_str(), user, "Clip exported");
        Ok(clip)
    }

    /// A segment or an init from the upload queue, or from the bucket once it went there.
    async fn read(&self, key: &str) -> Result<Vec<u8>, AppError> {
        if let Ok(bytes) = tokio::fs::read(self.queue.join(key)).await {
            return Ok(bytes);
        }
        let bucket =
            self.bucket.as_ref().ok_or_else(|| AppError::NotFound(format!("{key} is gone from the queue, and there's no bucket")))?;
        bucket.get(key).await.map_err(AppError::Upstream)
    }

    async fn remux(&self, joined: &[u8]) -> Result<Vec<u8>, AppError> {
        tokio::fs::create_dir_all(&self.scratch)
            .await
            .map_err(|error| AppError::Upstream(format!("can't create the clips' folder: {error}")))?;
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
        result.map_err(AppError::Upstream)
    }
}

fn total(segments: &[Segment]) -> i64 {
    segments.iter().map(|segment| segment.bytes).sum()
}

async fn remove(file: &Path) {
    let _ = tokio::fs::remove_file(file).await;
}
