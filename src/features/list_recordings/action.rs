use super::db::queries;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// The longest span one request lists.
const MAX_SPAN_MS: i64 = 7 * 86_400_000;
/// Segments closer than this make one recording: the cut between two segments leaves a few milliseconds.
const JOIN_GAP_MS: i64 = 1500;

/// One stretch of recording without a break.
#[derive(Debug, Clone)]
pub struct Recording {
    pub camera: String,
    pub stream: &'static str,
    pub from: i64,
    pub to: i64,
    pub segments: u64,
    pub bytes: i64,
    /// An incident holds part of it.
    pub pinned: bool,
}

/// What was recorded in a span, as stretches without a break per camera and stream: what the archive in the web
/// app shows and what a clip can be cut from.
pub struct ListRecordings {
    db: Db,
}

impl ListRecordings {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    /// The last day without `from` and `to`.
    pub async fn run(&self, camera: Option<&str>, from: Option<i64>, to: Option<i64>) -> Result<Vec<Recording>, AppError> {
        let now = now_ms();
        let to = to.unwrap_or(now);
        let from = from.unwrap_or(to - 86_400_000);
        if to <= from || to - from > MAX_SPAN_MS {
            return Err(AppError::InvalidInput("from and to: a span of up to 7 days, from before to".into()));
        }
        let mut tx = self.db.begin().await?;
        let segments = queries::overlapping(&mut tx, from, to).await?;
        tx.commit().await?;
        let mut recordings: Vec<Recording> = Vec::new();
        for segment in segments.iter().filter(|segment| camera.is_none_or(|camera| segment.camera == camera)) {
            let end = segment.started_at + segment.duration_ms;
            let pinned = segment.pinned_until.is_some_and(|until| until > now);
            match recordings.last_mut() {
                Some(last)
                    if last.camera == segment.camera
                        && last.stream == segment.stream.as_str()
                        && segment.started_at - last.to <= JOIN_GAP_MS =>
                {
                    last.to = last.to.max(end);
                    last.segments += 1;
                    last.bytes += segment.bytes;
                    last.pinned |= pinned;
                }
                _ => recordings.push(Recording {
                    camera: segment.camera.clone(),
                    stream: segment.stream.as_str(),
                    from: segment.started_at,
                    to: end,
                    segments: 1,
                    bytes: segment.bytes,
                    pinned,
                }),
            }
        }
        Ok(recordings)
    }
}
