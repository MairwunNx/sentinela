use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::entities::arming;
use crate::entities::camera::Camera;
use crate::entities::sound_threshold;
use crate::shared::infra::db::Db;
use crate::shared::infra::events::{Event, EventKind, EventSender, Severity};
use crate::shared::infra::media::Media;
use crate::shared::lib::loudness::{BackgroundLevel, level_db};
use crate::shared::lib::retry::Retry;
use crate::shared::lib::time::now_ms;

/// How often the detector looks at the guard's mode and the thresholds.
const MODE_CHECK: Duration = Duration::from_secs(2);

/// Listens to each enabled camera's substream while the home is guarded, in windows of 100 ms, and sends a
/// `Sound` event when a window rises over the background by the camera's threshold: the one an admin confirmed
/// after a calibration, or `detection.sound_threshold_db`.
pub struct DetectSound {
    db: Db,
    cameras: Vec<Camera>,
    media: Arc<Media>,
    bus: EventSender,
    default_threshold_db: f64,
    repeat_ms: i64,
}

impl DetectSound {
    pub fn new(db: Db, cameras: Vec<Camera>, media: Arc<Media>, bus: EventSender, default_threshold_db: f64, repeat_ms: i64) -> Self {
        let cameras = cameras.into_iter().filter(|camera| camera.enabled && camera.substream().is_some()).collect();
        Self { db, cameras, media, bus, default_threshold_db, repeat_ms }
    }

    /// Starts listening to every camera when the home becomes guarded and stops when it's disarmed, until `stop`.
    pub async fn run(&self, mut stop: watch::Receiver<bool>) {
        let mut listens: HashMap<String, Supervised> = HashMap::new();
        let (thresholds, _) = watch::channel(HashMap::<String, f64>::new());
        let mut interval = tokio::time::interval(MODE_CHECK);
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                _ = stop.changed() => break,
            }
            let (guarded, saved) = match self.read().await {
                Ok(read) => read,
                Err(error) => {
                    tracing::error!("Sound detection can't read the guard's mode: {error}");
                    continue;
                }
            };
            if !guarded {
                if !listens.is_empty() {
                    tracing::info!("Sound detection stops");
                }
                for task in listens.drain().filter_map(|(_, listen)| listen.task) {
                    task.abort();
                }
                continue;
            }
            thresholds.send_if_modified(|current| {
                let changed = *current != saved;
                *current = saved.clone();
                changed
            });
            let now = now_ms();
            for camera in &self.cameras {
                let listen = listens.entry(camera.name.clone()).or_default();
                if listen.task.as_ref().is_some_and(|task| task.is_finished()) {
                    listen.task = None;
                    listen.next_start = listen.retry.next_start(listen.started, now);
                }
                if listen.task.is_some() || now < listen.next_start {
                    continue;
                }
                if listen.retry.failures == 0 {
                    tracing::info!(camera = camera.name, "Sound detection starts");
                }
                listen.started = now;
                listen.task = Some(tokio::spawn(listen_to(
                    camera.clone(),
                    self.media.clone(),
                    thresholds.subscribe(),
                    self.default_threshold_db,
                    self.bus.clone(),
                    self.repeat_ms,
                )));
            }
        }
        for task in listens.drain().filter_map(|(_, listen)| listen.task) {
            task.abort();
        }
    }

    /// Whether the home is guarded, in any mode from the exit delay through the alarm, and the saved thresholds.
    async fn read(&self) -> Result<(bool, HashMap<String, f64>), sqlx::Error> {
        let mut tx = self.db.begin().await?;
        let state = arming::find(&mut tx).await?;
        let thresholds = sound_threshold::list(&mut tx).await?;
        tx.commit().await?;
        let guarded = state.is_some_and(|state| state.mode.guards());
        Ok((guarded, thresholds.into_iter().map(|threshold| (threshold.camera, threshold.excess_db)).collect()))
    }
}

/// One camera's listening and its restarts.
#[derive(Default)]
struct Supervised {
    task: Option<JoinHandle<()>>,
    started: i64,
    next_start: i64,
    retry: Retry,
}

/// Listens to one camera until its stream ends.
async fn listen_to(
    camera: Camera,
    media: Arc<Media>,
    thresholds: watch::Receiver<HashMap<String, f64>>,
    default_threshold_db: f64,
    bus: EventSender,
    repeat_ms: i64,
) {
    let stream = camera.substream().expect("only cameras with a substream are heard").to_owned();
    let mut sound = match media.sound(&stream) {
        Ok(sound) => sound,
        Err(error) => {
            tracing::error!(camera = camera.name, "{error}");
            return;
        }
    };
    let mut background = BackgroundLevel::default();
    let mut last_event: Option<i64> = None;
    while let Some(window) = sound.next().await {
        let level = level_db(&window);
        let before = background.level();
        let Some(excess) = background.excess(level) else { continue };
        let threshold = thresholds.borrow().get(&camera.name).copied().unwrap_or(default_threshold_db);
        if excess < threshold {
            continue;
        }
        let now = now_ms();
        if last_event.is_some_and(|last| now - last < repeat_ms) {
            continue;
        }
        last_event = Some(now);
        let background_db = before.unwrap_or(level);
        let event = Event {
            source: "sound".into(),
            camera: Some(camera.name.clone()),
            zone: camera.zones.first().cloned(),
            kind: EventKind::Sound,
            confidence: 1.0,
            at: now,
            severity: Severity::Info,
            detail: Some(format!("{level:.1} dBFS, {excess:.1} dB over the background of {background_db:.1} dBFS")),
            picture: None,
        };
        if bus.send(event).await.is_err() {
            return;
        }
    }
    tracing::warn!(camera = camera.name, "The substream's sound ended: sound detection tries again");
}
