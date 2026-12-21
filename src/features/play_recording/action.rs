use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::camera::Camera;
use crate::entities::segment::{self, Stream};
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// The longest span one playlist covers: about 7,000 pieces of the substream.
const MAX_SPAN_MS: i64 = 6 * 3_600_000;
/// Pieces closer than this play on without a break: a cut between two leaves a few milliseconds.
const JOIN_GAP_MS: i64 = 1500;

/// One piece of the playlist.
#[derive(Debug, Clone)]
pub struct Piece {
    /// The segment's ID: its bytes, and its init when [Piece::starts] is set, come from `/api/recordings/segments`.
    pub id: i64,
    pub started_at: i64,
    pub duration_ms: i64,
    /// A new run begins here: the first piece, a new init after a reconnection, or a gap in the recording. The
    /// player takes the init again and restarts its clock at `started_at`.
    pub starts: bool,
}

/// The archive of a camera as a playlist: the recorded pieces of one stream in a span, in order, each run without a
/// break marked where it begins. The journal notes who watched what.
pub struct PlayRecording {
    db: Db,
    cameras: Vec<Camera>,
}

impl PlayRecording {
    pub fn new(db: Db, cameras: Vec<Camera>) -> Self {
        Self { db, cameras }
    }

    /// `user` is who asked on that channel: a Telegram ID for the web app.
    pub async fn run(&self, actor: Actor, user: &str, camera: &str, stream: Stream, from: i64, to: i64) -> Result<Vec<Piece>, AppError> {
        if !self.cameras.iter().any(|known| known.name == camera) {
            return Err(AppError::NotFound(format!("no camera {camera}")));
        }
        if to <= from || to - from > MAX_SPAN_MS {
            return Err(AppError::InvalidInput("from and to: a span of up to 6 hours, from before to".into()));
        }
        let mut tx = self.db.begin().await?;
        let segments = segment::of_stream(&mut tx, camera, stream, from, to).await?;
        if segments.is_empty() {
            tx.commit().await?;
            return Err(AppError::NotFound(format!("{camera}: no recording of the {} stream in that span", stream.as_str())));
        }
        let detail = Some(format!("{camera} {} {from}–{to}, user {user}", stream.as_str()));
        audit::create(&mut tx, &AuditEntry { at: now_ms(), actor, action: "archive", from_mode: None, to_mode: None, detail }).await?;
        tx.commit().await?;
        let mut pieces: Vec<Piece> = Vec::with_capacity(segments.len());
        let mut previous: Option<(&Option<String>, i64)> = None;
        for segment in &segments {
            let starts = match previous {
                Some((init, end)) => init != &segment.init_path || segment.started_at - end > JOIN_GAP_MS,
                None => true,
            };
            pieces.push(Piece { id: segment.id, started_at: segment.started_at, duration_ms: segment.duration_ms, starts });
            previous = Some((&segment.init_path, segment.started_at + segment.duration_ms));
        }
        Ok(pieces)
    }
}
