use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;

use crate::entities::arming;
use crate::entities::camera::Camera;
use crate::shared::infra::activity::Activity;
use crate::shared::infra::db::Db;
use crate::shared::infra::detector::{Detector, Found};
use crate::shared::infra::events::{Event, EventKind, EventSender, Severity};
use crate::shared::infra::media::Media;
use crate::shared::infra::snapshots::Snapshots;
use crate::shared::lib::picture::Rect;
use crate::shared::lib::rgb::RgbPicture;
use crate::shared::lib::time::now_ms;

/// How often the detector looks at the guard's mode.
const MODE_CHECK: Duration = Duration::from_secs(2);
/// The frames around the people on the still.
const FRAME_COLOUR: [u8; 3] = [255, 48, 48];
const JPEG_QUALITY: u8 = 85;

/// The person detector's settings, from `[people]`.
#[derive(Debug, Clone)]
pub struct PeopleSettings {
    /// The model's label for a person.
    pub label: String,
    /// From 0 to 1.
    pub min_confidence: f32,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    /// A person is there when at least `hits` of the last `window` frames show one.
    pub hits: usize,
    pub window: usize,
    /// How long it keeps looking after the last motion.
    pub watch_ms: i64,
    pub repeat_ms: i64,
}

/// Looks for people while the home is guarded, only where the motion detector sees motion. It keeps each camera's
/// substream open in colour a few frames a second while guarded, and on motion asks the detector about the last
/// frames and then each new one. When enough of the last frames show a person, it sends a `Person` event with the
/// zone under the person's feet and a still with frames around everyone it found. It stops looking a few seconds
/// after the motion ends, so a quiet home costs no model runs.
pub struct DetectPeople {
    db: Db,
    cameras: Vec<Camera>,
    media: Arc<Media>,
    /// Each camera's detector: its own, or one that all cameras share and take turns at.
    detectors: HashMap<String, Arc<dyn Detector>>,
    activity: Activity,
    snapshots: Arc<Snapshots>,
    bus: EventSender,
    settings: PeopleSettings,
    /// When each camera sent its last event, across looks.
    last_event: Arc<Mutex<HashMap<String, i64>>>,
}

impl DetectPeople {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        db: Db,
        cameras: Vec<Camera>,
        media: Arc<Media>,
        detectors: HashMap<String, Arc<dyn Detector>>,
        activity: Activity,
        snapshots: Arc<Snapshots>,
        bus: EventSender,
        settings: PeopleSettings,
    ) -> Self {
        let cameras = cameras
            .into_iter()
            .filter(|camera| camera.enabled && camera.substream().is_some() && detectors.contains_key(&camera.name))
            .collect();
        Self { db, cameras, media, detectors, activity, snapshots, bus, settings, last_event: Arc::default() }
    }

    /// While the home is guarded, keeps each camera's colour substream open and looks at a camera while it moves,
    /// until `stop`. A stream that is already open spares FFmpeg's start and the wait for a key frame at each motion,
    /// and the frames from just before the motion reach the model first.
    pub async fn run(&self, mut stop: watch::Receiver<bool>) {
        let mut moved = self.activity.subscribe();
        let mut watched: HashMap<String, Watched> = HashMap::new();
        let mut guarded = false;
        let mut interval = tokio::time::interval(MODE_CHECK);
        loop {
            tokio::select! {
                _ = interval.tick() => {
                    guarded = match self.guarded().await {
                        Ok(guarded) => guarded,
                        Err(error) => {
                            tracing::error!("Person detection can't read the guard's mode: {error}");
                            continue;
                        }
                    };
                    if guarded {
                        self.open(&mut watched);
                    } else if !watched.is_empty() {
                        tracing::info!("Not guarded: the person detector closes its streams");
                        for (_, camera) in watched.drain() {
                            camera.task.abort();
                        }
                    }
                }
                camera = moved.recv() => match camera {
                    Ok(camera) if guarded => self.look(&mut watched, &camera),
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                },
                _ = stop.changed() => break,
            }
        }
        for (_, camera) in watched.drain() {
            camera.task.abort();
        }
    }

    /// Opens the stream of each camera that has none open, the first time or after its stream ended.
    fn open(&self, watched: &mut HashMap<String, Watched>) {
        for camera in &self.cameras {
            if watched.get(&camera.name).is_some_and(|watching| !watching.task.is_finished()) {
                continue;
            }
            let (until_sender, until) = watch::channel(0);
            let task = tokio::spawn(watch_camera(
                camera.clone(),
                self.media.clone(),
                self.detectors[&camera.name].clone(),
                self.snapshots.clone(),
                self.bus.clone(),
                self.settings.clone(),
                until,
                self.last_event.clone(),
            ));
            watched.insert(camera.name.clone(), Watched { task, until: until_sender });
        }
    }

    /// Looks at the camera until `watch_ms` after this motion.
    fn look(&self, watched: &mut HashMap<String, Watched>, name: &str) {
        self.open(watched);
        if let Some(watching) = watched.get(name) {
            watching.until.send_replace(now_ms() + self.settings.watch_ms);
        }
    }

    /// Detection runs in every guarded mode: from the exit delay through the alarm.
    async fn guarded(&self) -> Result<bool, sqlx::Error> {
        let mut tx = self.db.begin().await?;
        let state = arming::find(&mut tx).await?;
        tx.commit().await?;
        Ok(state.is_some_and(|state| state.mode.guards()))
    }
}

/// One camera's open stream, and until when it looks.
struct Watched {
    task: JoinHandle<()>,
    until: watch::Sender<i64>,
}

/// One look, from the motion until it rests: what the last frames showed, and how long the model took.
#[derive(Default)]
struct Look {
    recent: VecDeque<bool>,
    runs: u32,
    busy: Duration,
}

/// The point under a person's feet: the middle of the frame's bottom edge.
fn feet(rect: &Rect) -> (f64, f64) {
    ((rect[0] + rect[2]) / 2.0, rect[3])
}

/// Reads the camera's colour frames while the home is guarded, until the stream ends. It keeps the last `window` of
/// them, and while `until` is ahead it asks the detector: first about the kept frames, then about each new one.
#[allow(clippy::too_many_arguments)]
async fn watch_camera(
    camera: Camera,
    media: Arc<Media>,
    detector: Arc<dyn Detector>,
    snapshots: Arc<Snapshots>,
    bus: EventSender,
    settings: PeopleSettings,
    until: watch::Receiver<i64>,
    last_event: Arc<Mutex<HashMap<String, i64>>>,
) {
    let stream = camera.substream().expect("only cameras with a substream are watched").to_owned();
    let mut pictures = match media.pictures(&stream, settings.fps, settings.width, settings.height) {
        Ok(pictures) => pictures,
        Err(error) => {
            tracing::error!(camera = camera.name, "{error}");
            return;
        }
    };
    tracing::info!(camera = camera.name, "The person detector's stream is open");
    let mut kept: VecDeque<RgbPicture> = VecDeque::with_capacity(settings.window);
    let mut look: Option<Look> = None;
    loop {
        let Some(picture) = pictures.next().await else {
            tracing::warn!(camera = camera.name, "The substream ended: the person detector opens it again");
            return;
        };
        if now_ms() > *until.borrow() {
            if let Some(rested) = look.take() {
                let mean = rested.busy.as_millis() / u128::from(rested.runs.max(1));
                tracing::info!(camera = camera.name, frames = rested.runs, mean_ms = mean as u64, "No motion: the person detector rests");
            }
            if kept.len() == settings.window.max(1) {
                kept.pop_front();
            }
            kept.push_back(picture);
            continue;
        }
        let look = look.get_or_insert_with(|| {
            tracing::info!(camera = camera.name, earlier = kept.len(), "Motion: the person detector looks");
            Look::default()
        });
        let mut frames: Vec<RgbPicture> = kept.drain(..).collect();
        frames.push(picture);
        for picture in frames {
            if !ask(&camera, &detector, &snapshots, &bus, &settings, &last_event, look, picture).await {
                return;
            }
        }
    }
}

/// Asks the detector about one frame and sends a `Person` event when enough of the last frames show someone. False
/// when the detector fails or the bus is gone: the stream closes then, and opens again at the next check.
#[allow(clippy::too_many_arguments)]
async fn ask(
    camera: &Camera,
    detector: &Arc<dyn Detector>,
    snapshots: &Snapshots,
    bus: &EventSender,
    settings: &PeopleSettings,
    last_event: &Mutex<HashMap<String, i64>>,
    look: &mut Look,
    picture: RgbPicture,
) -> bool {
    let started = Instant::now();
    let asked = detector.clone();
    let min_confidence = settings.min_confidence;
    let Ok((picture, found)) = tokio::task::spawn_blocking(move || {
        let found = asked.detect(&picture, min_confidence);
        (picture, found)
    })
    .await
    else {
        return false;
    };
    look.busy += started.elapsed();
    look.runs += 1;
    let found = match found {
        Ok(found) => found,
        Err(error) => {
            tracing::error!(camera = camera.name, "The person detector failed: {error}");
            return false;
        }
    };
    let people: Vec<Found> = found.into_iter().filter(|found| found.label == settings.label && !camera.masked(feet(&found.rect))).collect();
    tracing::debug!(camera = camera.name, people = people.len(), ms = started.elapsed().as_millis() as u64, "Frame");
    let recent = &mut look.recent;
    if recent.len() == settings.window {
        recent.pop_front();
    }
    recent.push_back(!people.is_empty());
    let seen = recent.iter().filter(|&&seen| seen).count();
    if people.is_empty() || seen < settings.hits {
        return true;
    }
    let now = now_ms();
    {
        let mut last = last_event.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if last.get(&camera.name).is_some_and(|&at| now - at < settings.repeat_ms) {
            return true;
        }
        last.insert(camera.name.clone(), now);
    }
    let best = people.iter().max_by(|a, b| a.confidence.total_cmp(&b.confidence)).expect("people is not empty").clone();
    let still = still(picture, &people).await;
    let picture = match still {
        Ok(jpeg) => match snapshots.save(&camera.name, now, &jpeg).await {
            Ok(path) => Some(path),
            Err(error) => {
                tracing::error!(camera = camera.name, "{error}");
                None
            }
        },
        Err(error) => {
            tracing::error!(camera = camera.name, "Can't encode the still: {error}");
            None
        }
    };
    let count = if people.len() == 1 { "A person".to_owned() } else { format!("{} people", people.len()) };
    let event = Event {
        source: "people".into(),
        camera: Some(camera.name.clone()),
        zone: camera.zone_at(feet(&best.rect)),
        kind: EventKind::Person,
        confidence: best.confidence,
        at: now,
        severity: Severity::Info,
        detail: Some(format!("{count}, {:.0} % sure, in {seen} of the last {} frames", best.confidence * 100.0, recent.len())),
        picture,
    };
    bus.send(event).await.is_ok()
}

/// The frame as a JPEG with a frame around each person.
async fn still(mut picture: RgbPicture, people: &[Found]) -> Result<Vec<u8>, String> {
    let rects: Vec<Rect> = people.iter().map(|found| found.rect).collect();
    tokio::task::spawn_blocking(move || {
        let thickness = (picture.width / 400).max(2);
        for rect in &rects {
            picture.frame(rect, thickness, FRAME_COLOUR);
        }
        picture.jpeg(JPEG_QUALITY)
    })
    .await
    .map_err(|error| error.to_string())?
}
