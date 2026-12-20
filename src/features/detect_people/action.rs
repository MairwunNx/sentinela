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

/// Looks for people while the home is guarded, only where the motion detector sees motion: it reads the camera's
/// substream in colour a few frames a second and asks the detector. When enough of the last frames show a person, it
/// sends a `Person` event with the zone under the person's feet and a still with frames around everyone it found.
/// It stops looking a few seconds after the motion ends, so a quiet home costs no model runs.
pub struct DetectPeople {
    db: Db,
    cameras: Vec<Camera>,
    media: Arc<Media>,
    detector: Arc<dyn Detector>,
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
        detector: Arc<dyn Detector>,
        activity: Activity,
        snapshots: Arc<Snapshots>,
        bus: EventSender,
        settings: PeopleSettings,
    ) -> Self {
        let cameras = cameras.into_iter().filter(|camera| camera.enabled && camera.substream().is_some()).collect();
        Self { db, cameras, media, detector, activity, snapshots, bus, settings, last_event: Arc::default() }
    }

    /// Looks at a camera while it moves and the home is guarded, until `stop`.
    pub async fn run(&self, mut stop: watch::Receiver<bool>) {
        let mut moved = self.activity.subscribe();
        let mut looks: HashMap<String, Look> = HashMap::new();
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
                    if !guarded {
                        for (_, look) in looks.drain() {
                            look.task.abort();
                        }
                    }
                    looks.retain(|_, look| !look.task.is_finished());
                }
                camera = moved.recv() => match camera {
                    Ok(camera) if guarded => self.look(&mut looks, &camera),
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                },
                _ = stop.changed() => break,
            }
        }
        for (_, look) in looks.drain() {
            look.task.abort();
        }
    }

    /// Starts looking at the camera, or looks longer if it already does.
    fn look(&self, looks: &mut HashMap<String, Look>, name: &str) {
        let until = now_ms() + self.settings.watch_ms;
        if let Some(look) = looks.get(name).filter(|look| !look.task.is_finished()) {
            look.until.send_replace(until);
            return;
        }
        let Some(camera) = self.cameras.iter().find(|camera| camera.name == name) else { return };
        tracing::info!(camera = name, "Motion: the person detector looks");
        let (until_sender, until) = watch::channel(until);
        let task = tokio::spawn(look_at(
            camera.clone(),
            self.media.clone(),
            self.detector.clone(),
            self.snapshots.clone(),
            self.bus.clone(),
            self.settings.clone(),
            until,
            self.last_event.clone(),
        ));
        looks.insert(name.to_owned(), Look { task, until: until_sender });
    }

    /// Detection runs in every guarded mode: from the exit delay through the alarm.
    async fn guarded(&self) -> Result<bool, sqlx::Error> {
        let mut tx = self.db.begin().await?;
        let state = arming::find(&mut tx).await?;
        tx.commit().await?;
        Ok(state.is_some_and(|state| state.mode.guards()))
    }
}

/// One camera's look and how long it lasts.
struct Look {
    task: JoinHandle<()>,
    until: watch::Sender<i64>,
}

/// The point under a person's feet: the middle of the frame's bottom edge.
fn feet(rect: &Rect) -> (f64, f64) {
    ((rect[0] + rect[2]) / 2.0, rect[3])
}

/// Reads the camera's frames and asks the detector, until `until` passes or the stream ends.
#[allow(clippy::too_many_arguments)]
async fn look_at(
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
    let mut recent: VecDeque<bool> = VecDeque::with_capacity(settings.window);
    let mut runs = 0u32;
    let mut busy = Duration::ZERO;
    loop {
        if now_ms() > *until.borrow() {
            let mean = busy.as_millis() / u128::from(runs.max(1));
            tracing::info!(camera = camera.name, frames = runs, mean_ms = mean as u64, "No motion: the person detector rests");
            return;
        }
        let Some(picture) = pictures.next().await else {
            tracing::warn!(camera = camera.name, "The substream ended: the person detector stops");
            return;
        };
        let started = Instant::now();
        let asked = detector.clone();
        let min_confidence = settings.min_confidence;
        let Ok((picture, found)) = tokio::task::spawn_blocking(move || {
            let found = asked.detect(&picture, min_confidence);
            (picture, found)
        })
        .await
        else {
            return;
        };
        busy += started.elapsed();
        runs += 1;
        let found = match found {
            Ok(found) => found,
            Err(error) => {
                tracing::error!(camera = camera.name, "The person detector failed: {error}");
                return;
            }
        };
        let people: Vec<Found> =
            found.into_iter().filter(|found| found.label == settings.label && !camera.masked(feet(&found.rect))).collect();
        tracing::debug!(camera = camera.name, people = people.len(), ms = started.elapsed().as_millis() as u64, "Frame");
        if recent.len() == settings.window {
            recent.pop_front();
        }
        recent.push_back(!people.is_empty());
        let seen = recent.iter().filter(|&&seen| seen).count();
        if people.is_empty() || seen < settings.hits {
            continue;
        }
        let now = now_ms();
        {
            let mut last = last_event.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            if last.get(&camera.name).is_some_and(|&at| now - at < settings.repeat_ms) {
                continue;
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
        if bus.send(event).await.is_err() {
            return;
        }
    }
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
