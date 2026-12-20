use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::camera::Camera;
use crate::entities::segment::{self, ClipError, Clipper, MAX_CLIP_BYTES, Stream};
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// The longest span one clip may ask for.
const MAX_SPAN_MS: i64 = 3_600_000;

/// A clip ready to hand out.
pub struct Clip {
    pub bytes: Vec<u8>,
    pub stream: Stream,
    pub from: i64,
    pub to: i64,
}

/// Cuts a span of a camera's recordings into one MP4 that any player opens, never encoded again. The main stream
/// when it fits in 50 MB, the substream when it doesn't. The journal notes who took it.
pub struct ExportClip {
    db: Db,
    cameras: Vec<Camera>,
    clipper: Clipper,
}

impl ExportClip {
    pub fn new(db: Db, cameras: Vec<Camera>, clipper: Clipper) -> Self {
        Self { db, cameras, clipper }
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
        let (stream, segments) = segment::for_clip(&mut tx, camera, from, to).await?;
        let detail = Some(format!("{camera} {} {from}–{to}, user {user}", stream.as_str()));
        audit::create(&mut tx, &AuditEntry { at: now_ms(), actor, action: "clip", from_mode: None, to_mode: None, detail }).await?;
        tx.commit().await?;

        let cut = self.clipper.cut(&segments).await.map_err(|error| match error {
            ClipError::Missing(why) => AppError::NotFound(format!("{camera}: {why}")),
            ClipError::Tampered(why) => AppError::Conflict(why),
            ClipError::TooLarge => AppError::InvalidInput(format!(
                "the span takes more than {} MB even on the substream: ask a shorter one",
                MAX_CLIP_BYTES / 1_000_000
            )),
            ClipError::Failed(why) => AppError::Upstream(why),
        })?;
        let clip = Clip { bytes: cut.bytes, stream, from: cut.from, to: cut.to };
        tracing::info!(camera, stream = stream.as_str(), bytes = clip.bytes.len(), actor = actor.as_str(), user, "Clip exported");
        Ok(clip)
    }
}
