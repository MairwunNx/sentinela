use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::Mutex;
use tokio::time::Instant;

use super::db::queries;
use crate::entities::segment::{self, Segment, Usage, UsageBoard};
use crate::shared::infra::bucket::Bucket;
use crate::shared::infra::db::Db;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::notify::{Notification, Outbox, Severity, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// The bucket may fail this long before the owner hears of it: one failed upload is no outage.
const ALERT_AFTER_MS: i64 = 120_000;
/// Rows a step of the clean-up takes at once.
const BATCH: i64 = 500;
/// The key that ties the storage's alert to its all-clear.
const INCIDENT: &str = "storage";

/// The limits the recordings live within.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// How long the main stream stays when no incident holds it: the ring buffer.
    pub buffer_ms: i64,
    /// The bytes recordings may take in the bucket.
    pub budget_bytes: i64,
    /// The bytes the upload queue may take on the server's disk while the bucket is out of reach.
    pub queue_bytes: i64,
}

/// What one pass did.
#[derive(Debug, Default)]
pub struct Stored {
    pub uploaded: u64,
    /// Waiting segments the queue's ceiling dropped before they reached the bucket.
    pub dropped: u64,
    /// Main-stream segments past the ring buffer.
    pub expired: u64,
    /// Segments the budget pushed out of the bucket.
    pub evicted: u64,
}

/// Moves the recordings off the server and keeps them within their limits: uploads the queue to the bucket, drops
/// the oldest waiting segments past the queue's ceiling, deletes the main stream past the ring buffer, and the
/// oldest segments past the budget. Segments an incident holds stay until their time is up. When the bucket stays
/// out of reach, the owner gets an alert, and another once the uploads go through again.
pub struct StoreRecordings {
    db: Db,
    bucket: Option<Bucket>,
    queue: PathBuf,
    limits: Limits,
    outbox: Outbox,
    metrics: Arc<Metrics>,
    usage: Arc<UsageBoard>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// The files of a crash, swept once at the first pass.
    swept: bool,
    /// The bytes in the bucket, read once and kept since: only this action uploads and deletes.
    stored_bytes: Option<i64>,
    /// Inits uploaded since the start: each goes up once per run, which costs a kilobyte.
    inits: HashSet<String>,
    down_since: Option<i64>,
    alerted: bool,
    dropped_while_down: u64,
}

impl StoreRecordings {
    pub fn new(
        db: Db,
        bucket: Option<Bucket>,
        queue: PathBuf,
        limits: Limits,
        outbox: Outbox,
        metrics: Arc<Metrics>,
        usage: Arc<UsageBoard>,
    ) -> Self {
        Self { db, bucket, queue, limits, outbox, metrics, usage, state: Mutex::new(State::default()) }
    }

    /// One pass. With a `deadline`, as at a stop, it only uploads what fits before it.
    pub async fn run(&self, deadline: Option<Instant>) -> Result<Stored, AppError> {
        let mut state = self.state.lock().await;
        let mut stored = Stored::default();
        if !state.swept {
            self.sweep().await?;
            state.swept = true;
        }
        if state.stored_bytes.is_none() {
            let mut tx = self.db.begin().await?;
            let sizes = queries::uploaded_sizes(&mut tx).await?;
            tx.commit().await?;
            state.stored_bytes = Some(sizes.iter().sum());
        }

        let mut tx = self.db.begin().await?;
        let mut queue = queries::queued(&mut tx).await?;
        tx.commit().await?;
        let failure = self.upload(&mut state, &mut queue, deadline, &mut stored).await?;
        let now = now_ms();
        self.watch_bucket(&mut state, failure, stored.uploaded, now);
        if deadline.is_some() {
            return Ok(stored);
        }

        stored.dropped = self.cap_queue(&queue, now).await?;
        if stored.dropped > 0 {
            state.dropped_while_down += stored.dropped;
            tracing::warn!(dropped = stored.dropped, "The upload queue is full: the oldest segments no incident holds are gone");
            if self.bucket.is_some() && !state.alerted {
                self.alert(&state, now);
                state.alerted = true;
            }
        }
        stored.expired = self.expire_buffer(&mut state, now).await?;
        stored.evicted = self.keep_budget(&mut state, now).await?;
        self.measure(&state, &queue, now);
        Ok(stored)
    }

    /// Uploads waiting segments, the oldest first, until the queue is empty, the deadline passes, or the bucket
    /// fails: the failure, if any. Uploaded ones leave `queue`.
    async fn upload(
        &self,
        state: &mut State,
        queue: &mut Vec<Segment>,
        deadline: Option<Instant>,
        stored: &mut Stored,
    ) -> Result<Option<String>, AppError> {
        let Some(bucket) = &self.bucket else { return Ok(None) };
        let mut done = HashSet::new();
        let mut failure = None;
        for segment in queue.iter() {
            if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                break;
            }
            let file = self.queue.join(&segment.path);
            if !tokio::fs::try_exists(&file).await.unwrap_or(false) {
                tracing::error!(path = segment.path, "A waiting segment's file is gone: its row goes too");
                self.forget(segment.id).await?;
                done.insert(segment.id);
                continue;
            }
            if let Some(init) = &segment.init_path
                && !state.inits.contains(init)
            {
                if let Err(error) = bucket.upload_file(&self.queue.join(init), init).await {
                    failure = Some(error);
                    break;
                }
                state.inits.insert(init.clone());
            }
            if let Err(error) = bucket.upload_file(&file, &segment.path).await {
                failure = Some(error);
                break;
            }
            let mut tx = self.db.begin().await?;
            segment::set_uploaded(&mut tx, segment.id, now_ms()).await?;
            tx.commit().await?;
            remove(&file).await;
            *state.stored_bytes.get_or_insert(0) += segment.bytes;
            stored.uploaded += 1;
            done.insert(segment.id);
        }
        queue.retain(|segment| !done.contains(&segment.id));
        Ok(failure)
    }

    /// Follows whether the bucket takes uploads, and tells the owner when it stays down and when it's back.
    fn watch_bucket(&self, state: &mut State, failure: Option<String>, uploaded: u64, now: i64) {
        match failure {
            Some(error) => {
                if state.down_since.is_none() {
                    tracing::warn!("The bucket fails, segments wait in the queue: {error}");
                }
                let since = *state.down_since.get_or_insert(now);
                if !state.alerted && now - since >= ALERT_AFTER_MS {
                    tracing::error!("The bucket is still out of reach: {error}");
                    self.alert(state, now);
                    state.alerted = true;
                }
            }
            None if uploaded > 0 || self.bucket.is_some() => {
                if let Some(since) = state.down_since.take() {
                    tracing::info!(down_ms = now - since, uploaded, "The bucket takes uploads again");
                    if state.alerted {
                        self.all_clear(state, now, since);
                    }
                    state.alerted = false;
                    state.dropped_while_down = 0;
                }
            }
            None => {}
        }
    }

    /// Drops the oldest waiting segments no incident holds until the queue fits under its ceiling.
    async fn cap_queue(&self, queue: &[Segment], now: i64) -> Result<u64, AppError> {
        let mut bytes: i64 = queue.iter().map(|segment| segment.bytes).sum();
        let mut dropped = 0;
        for segment in queue.iter().filter(|segment| !pinned(segment, now)) {
            if bytes <= self.limits.queue_bytes {
                break;
            }
            remove(&self.queue.join(&segment.path)).await;
            self.forget(segment.id).await?;
            bytes -= segment.bytes;
            dropped += 1;
        }
        Ok(dropped)
    }

    /// Deletes the main stream past the ring buffer, wherever it lies.
    async fn expire_buffer(&self, state: &mut State, now: i64) -> Result<u64, AppError> {
        let mut tx = self.db.begin().await?;
        let past = queries::past_buffer(&mut tx, now - self.limits.buffer_ms, now, BATCH).await?;
        tx.commit().await?;
        let mut expired = 0;
        for segment in &past {
            if self.delete(state, segment).await? {
                expired += 1;
            }
        }
        Ok(expired)
    }

    /// Deletes the oldest segments in the bucket no incident holds until the rest fit in the budget.
    async fn keep_budget(&self, state: &mut State, now: i64) -> Result<u64, AppError> {
        let mut evicted = 0;
        while state.stored_bytes.unwrap_or(0) > self.limits.budget_bytes {
            let mut tx = self.db.begin().await?;
            let oldest = queries::oldest_unpinned_uploaded(&mut tx, now, BATCH).await?;
            tx.commit().await?;
            if oldest.is_empty() {
                break;
            }
            let mut any = false;
            for segment in &oldest {
                if state.stored_bytes.unwrap_or(0) <= self.limits.budget_bytes {
                    break;
                }
                if self.delete(state, segment).await? {
                    evicted += 1;
                    any = true;
                }
            }
            if !any {
                break;
            }
        }
        Ok(evicted)
    }

    /// Deletes a segment from the bucket or the queue, then its row. False when the bucket is down or refused:
    /// the segment stays for a later pass.
    async fn delete(&self, state: &mut State, segment: &Segment) -> Result<bool, AppError> {
        if segment.uploaded_at.is_some() {
            let Some(bucket) = &self.bucket else { return Ok(false) };
            if state.down_since.is_some() {
                return Ok(false);
            }
            if let Err(error) = bucket.delete(&segment.path).await {
                tracing::warn!("Can't delete a segment from the bucket yet: {error}");
                state.down_since.get_or_insert(now_ms());
                return Ok(false);
            }
            *state.stored_bytes.get_or_insert(0) -= segment.bytes;
        } else {
            remove(&self.queue.join(&segment.path)).await;
        }
        self.forget(segment.id).await?;
        Ok(true)
    }

    async fn forget(&self, id: i64) -> Result<(), AppError> {
        let mut tx = self.db.begin().await?;
        segment::delete(&mut tx, id).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Removes what a crash left in the queue: half-written files and segments the index never got.
    async fn sweep(&self) -> Result<(), AppError> {
        let mut folders = vec![self.queue.clone()];
        let mut swept = 0;
        while let Some(folder) = folders.pop() {
            let Ok(mut entries) = tokio::fs::read_dir(&folder).await else { continue };
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                if entry.file_type().await.is_ok_and(|kind| kind.is_dir()) {
                    folders.push(path);
                    continue;
                }
                let Ok(key) = path.strip_prefix(&self.queue) else { continue };
                let key = key.to_string_lossy().replace('\\', "/");
                let orphan = match path.extension().and_then(|extension| extension.to_str()) {
                    Some("part") => true,
                    Some("m4s") => {
                        let mut tx = self.db.begin().await?;
                        let known = segment::find_by_path(&mut tx, &key).await?;
                        tx.commit().await?;
                        known.is_none_or(|segment| segment.uploaded_at.is_some())
                    }
                    _ => false,
                };
                if orphan {
                    remove(&path).await;
                    swept += 1;
                }
            }
        }
        if swept > 0 {
            tracing::info!(files = swept, "Swept the upload queue");
        }
        Ok(())
    }

    fn alert(&self, state: &State, now: i64) {
        let minutes = state.down_since.map_or(0, |since| (now - since) / 60_000);
        let gb = self.limits.queue_bytes as f64 / 1e9;
        let mut notification = Notification::new(
            Severity::Warning,
            Text::new(
                "Recordings can't reach the storage",
                "Las grabaciones no llegan al almacenamiento",
                "Записи не доходят до хранилища",
            ),
            Text::new(
                format!(
                    "The bucket hasn't taken an upload for {minutes} min. Recordings wait on the server, up to {gb:.1} GB, then the oldest go. Dropped so far: {}.",
                    state.dropped_while_down
                ),
                format!(
                    "El bucket no acepta subidas desde hace {minutes} min. Las grabaciones esperan en el servidor hasta {gb:.1} GB, después se pierden las más antiguas. Perdidas hasta ahora: {}.",
                    state.dropped_while_down
                ),
                format!(
                    "Бакет не принимает выгрузку {minutes} мин. Записи ждут на сервере до {gb:.1} ГБ, потом теряются самые старые. Уже потеряно: {}.",
                    state.dropped_while_down
                ),
            ),
            now,
        );
        notification.incident = Some(INCIDENT.into());
        self.outbox.post(notification);
    }

    fn all_clear(&self, state: &State, now: i64, since: i64) {
        let minutes = (now - since) / 60_000;
        let mut notification = Notification::new(
            Severity::Warning,
            Text::new("The storage is back", "El almacenamiento ha vuelto", "Хранилище снова доступно"),
            Text::new(
                format!(
                    "Uploads go through again after {minutes} min, the queue catches up by itself. Segments lost: {}.",
                    state.dropped_while_down
                ),
                format!(
                    "Las subidas funcionan de nuevo tras {minutes} min, la cola se pone al día sola. Segmentos perdidos: {}.",
                    state.dropped_while_down
                ),
                format!("Выгрузка снова идёт после {minutes} мин, очередь догонит сама. Потеряно сегментов: {}.", state.dropped_while_down),
            ),
            now,
        );
        notification.incident = Some(INCIDENT.into());
        notification.closes = true;
        self.outbox.post(notification);
    }

    fn measure(&self, state: &State, queue: &[Segment], now: i64) {
        let queued: i64 = queue.iter().map(|segment| segment.bytes).sum();
        self.usage.write(Usage {
            stored_bytes: state.stored_bytes.unwrap_or(0),
            queued_bytes: queued,
            bucket_up: self.bucket.as_ref().map(|_| state.down_since.is_none()),
            at: now,
        });
        self.metrics.set_gauge(
            "sentinela_recording_queue_bytes",
            "Bytes of segments waiting on the server's disk for the upload.",
            &[],
            queued as f64,
        );
        self.metrics.set_gauge(
            "sentinela_recording_stored_bytes",
            "Bytes of segments in the bucket.",
            &[],
            state.stored_bytes.unwrap_or(0) as f64,
        );
        if self.bucket.is_some() {
            self.metrics.set_gauge(
                "sentinela_storage_up",
                "1 while the bucket takes uploads, 0 while it fails.",
                &[],
                f64::from(u8::from(state.down_since.is_none())),
            );
        }
    }
}

fn pinned(segment: &Segment, now: i64) -> bool {
    segment.pinned_until.is_some_and(|until| until > now)
}

async fn remove(file: &Path) {
    if let Err(error) = tokio::fs::remove_file(file).await
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!("Can't remove {}: {error}", file.display());
    }
}
