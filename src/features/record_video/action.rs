use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::db::queries;
use crate::entities::segment::{self, NewSegment, Stream};
use crate::shared::infra::db::Db;
use crate::shared::infra::go2rtc::{Go2rtc, Mp4};
use crate::shared::lib::crypto::sha256_hex;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::fmp4::{Init, Output, Piece, Splitter};
use crate::shared::lib::time::{now_ms, utc_stamp};

/// A segment ends at the first key frame this long after its start. The cameras send a key frame every 2 s on the
/// main stream and every 1–3 s on the substream, so segments come out at 2–4 s.
const MIN_SEGMENT_MS: u64 = 1800;
/// The pause before go2rtc is asked again after the stream broke.
const RETRY: Duration = Duration::from_secs(2);

/// One stream to record.
#[derive(Debug, Clone)]
pub struct Target {
    pub camera: String,
    pub stream: Stream,
    /// go2rtc's name of the stream.
    pub source: String,
}

/// What one run recorded.
#[derive(Debug, Default)]
pub struct Recorded {
    pub segments: u64,
    pub bytes: u64,
}

/// Records one stream while the home is guarded: reads it from go2rtc as fragmented MP4, cuts it into segments at
/// key frames, and puts each into the upload queue on disk and into the index, with its SHA-256 chained to the
/// camera's segment before. A stream that breaks keeps what it sent and goes on in a new segment once it returns.
pub struct RecordVideo {
    db: Db,
    go2rtc: Arc<Go2rtc>,
    queue: PathBuf,
}

/// Where a connection's decode time meets the wall clock.
#[derive(Clone, Copy)]
struct Clock {
    wall_ms: i64,
    tick: u64,
    timescale: u64,
}

impl RecordVideo {
    pub fn new(db: Db, go2rtc: Arc<Go2rtc>, queue: PathBuf) -> Self {
        Self { db, go2rtc, queue }
    }

    /// Records until `stop` turns true, then closes the segment it holds.
    pub async fn run(&self, target: &Target, mut stop: watch::Receiver<bool>) -> Recorded {
        let mut recorded = Recorded::default();
        while !*stop.borrow_and_update() {
            match self.go2rtc.mp4(&target.source).await {
                Ok(mp4) => {
                    tracing::info!(camera = target.camera, stream = target.stream.as_str(), "Recording");
                    self.record(target, mp4, &mut stop, &mut recorded).await;
                }
                Err(error) => tracing::warn!(camera = target.camera, stream = target.stream.as_str(), "Can't record yet: {error}"),
            }
            if *stop.borrow() {
                break;
            }
            tokio::select! {
                () = tokio::time::sleep(RETRY) => {}
                _ = stop.changed() => {}
            }
        }
        recorded
    }

    /// Records one connection until it breaks or the stop comes.
    async fn record(&self, target: &Target, mut mp4: Mp4, stop: &mut watch::Receiver<bool>, recorded: &mut Recorded) {
        let mut splitter = Splitter::new(MIN_SEGMENT_MS);
        let mut clock = None;
        let mut init_path = None;
        loop {
            let chunk = tokio::select! {
                chunk = mp4.chunk() => chunk,
                _ = stop.changed() => break,
            };
            let outputs = match chunk {
                Ok(Some(bytes)) => splitter.push(&bytes),
                Ok(None) => {
                    tracing::warn!(camera = target.camera, stream = target.stream.as_str(), "go2rtc ended the stream");
                    break;
                }
                Err(error) => {
                    tracing::warn!(camera = target.camera, stream = target.stream.as_str(), "{error}");
                    break;
                }
            };
            let outputs = match outputs {
                Ok(outputs) => outputs,
                Err(error) => {
                    tracing::warn!(camera = target.camera, stream = target.stream.as_str(), "The stream isn't valid MP4: {error}");
                    break;
                }
            };
            for output in outputs {
                match output {
                    Output::Init(init) => init_path = self.keep_init(target, &init).await,
                    Output::Piece(piece) => self.save(target, &splitter, init_path.as_deref(), &mut clock, piece, recorded).await,
                }
            }
        }
        // What the stream sent up to the break or the stop is a segment of its own: it starts with a key frame.
        if let Some(piece) = splitter.finish() {
            self.save(target, &splitter, init_path.as_deref(), &mut clock, piece, recorded).await;
        }
    }

    /// Writes the stream's init into the queue once: every segment after it names it.
    async fn keep_init(&self, target: &Target, init: &Init) -> Option<String> {
        let hash = sha256_hex(&init.bytes);
        let key = format!("{}/{}/init/{}.mp4", target.camera, target.stream.as_str(), &hash[..16]);
        let file = self.queue.join(&key);
        if tokio::fs::try_exists(&file).await.unwrap_or(false) {
            return Some(key);
        }
        match write_atomically(&file, &init.bytes).await {
            Ok(()) => Some(key),
            Err(error) => {
                tracing::error!("Can't keep the init of {}: {error}", target.source);
                None
            }
        }
    }

    async fn save(
        &self,
        target: &Target,
        splitter: &Splitter,
        init_path: Option<&str>,
        clock: &mut Option<Clock>,
        piece: Piece,
        recorded: &mut Recorded,
    ) {
        let (Some(init), Some(init_path)) = (splitter.init(), init_path) else { return };
        if piece.bytes.is_empty() {
            return;
        }
        let timescale = u64::from(init.timescale.max(1));
        let duration_ms = ((piece.end - piece.start) * 1000 / timescale) as i64;
        // The first segment of a connection has just arrived whole: it began its duration ago.
        let clock = *clock.get_or_insert(Clock { wall_ms: now_ms() - duration_ms, tick: piece.start, timescale });
        let started_at = clock.wall_ms + (piece.start.saturating_sub(clock.tick) * 1000 / clock.timescale) as i64;
        match self.store(target, init_path, started_at, duration_ms, &piece.bytes).await {
            Ok(()) => {
                recorded.segments += 1;
                recorded.bytes += piece.bytes.len() as u64;
            }
            Err(error) => tracing::error!(camera = target.camera, stream = target.stream.as_str(), "Can't keep a segment: {error}"),
        }
    }

    /// The file first, then the row: a file without a row is swept, a row never points at nothing.
    async fn store(&self, target: &Target, init_path: &str, started_at: i64, duration_ms: i64, bytes: &[u8]) -> Result<(), AppError> {
        let stamp = utc_stamp(started_at);
        let day = format!("{}-{}-{}", &stamp[0..4], &stamp[4..6], &stamp[6..8]);
        let path = format!("{}/{}/{day}/{}-{:03}.m4s", target.camera, target.stream.as_str(), &stamp[9..15], started_at.rem_euclid(1000));
        write_atomically(&self.queue.join(&path), bytes).await.map_err(AppError::Upstream)?;
        let sha256 = sha256_hex(bytes);
        let mut tx = self.db.begin().await?;
        let prev_sha256 = queries::last_sha256(&mut tx, &target.camera).await?;
        let segment = NewSegment {
            camera: target.camera.clone(),
            stream: target.stream,
            path,
            init_path: init_path.to_owned(),
            started_at,
            duration_ms,
            bytes: bytes.len() as i64,
            sha256,
            prev_sha256,
        };
        segment::create(&mut tx, &segment).await?;
        tx.commit().await?;
        tracing::debug!(path = segment.path, bytes = segment.bytes, duration_ms, "Segment recorded");
        Ok(())
    }
}

/// Writes beside the target and renames, so the queue never holds half a file under its real name.
async fn write_atomically(file: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(folder) = file.parent() {
        tokio::fs::create_dir_all(folder).await.map_err(|error| format!("can't create {}: {error}", folder.display()))?;
    }
    let part = file.with_extension("part");
    tokio::fs::write(&part, bytes).await.map_err(|error| format!("can't write {}: {error}", part.display()))?;
    tokio::fs::rename(&part, file).await.map_err(|error| format!("can't write {}: {error}", file.display()))
}
