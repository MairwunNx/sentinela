use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;

use crate::entities::arming;
use crate::entities::camera::Camera;
use crate::shared::infra::activity::Activity;
use crate::shared::infra::db::Db;
use crate::shared::infra::events::{Event, EventKind, EventSender, Severity};
use crate::shared::infra::media::Media;
use crate::shared::infra::scene::SceneChanges;
use crate::shared::lib::picture::{Background, Layout, Rect};
use crate::shared::lib::retry::Retry;
use crate::shared::lib::time::now_ms;

/// How often the detector looks at the guard's mode.
const MODE_CHECK: Duration = Duration::from_secs(2);
/// How fast the background follows the picture, per frame: where nothing moves, and where something does.
const LEARN: f32 = 0.05;
const LEARN_MOVING: f32 = 0.005;
/// How fast it follows while the picture settles after the light changed.
const LEARN_SETTLING: f32 = 0.5;
/// A frame this much brighter or darker than the background, as a share, is a light switched or the exposure.
const LIGHT_BRIGHTNESS: f64 = 0.2;

/// The motion detector's settings, from `[detection]`.
#[derive(Debug, Clone)]
pub struct MotionSettings {
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    pub pixel_threshold: u8,
    /// From 0 to 1.
    pub min_area: f64,
    pub frames: u32,
    /// From 0 to 1.
    pub light_change: f64,
    pub settle_ms: i64,
    pub repeat_ms: i64,
}

/// Watches each enabled camera's substream for motion while the home is guarded, and sends a `Motion` event with
/// the zone and the share of it that moved, and tells [Activity] while something moves. A change of most of the picture at once is the light or the camera's
/// exposure: the detector takes the new picture as its background and stays quiet until it calms down. A turn of
/// the camera does the same.
pub struct DetectMotion {
    db: Db,
    cameras: Vec<Camera>,
    media: Arc<Media>,
    scene: SceneChanges,
    activity: Activity,
    bus: EventSender,
    settings: MotionSettings,
}

impl DetectMotion {
    pub fn new(
        db: Db,
        cameras: Vec<Camera>,
        media: Arc<Media>,
        scene: SceneChanges,
        activity: Activity,
        bus: EventSender,
        settings: MotionSettings,
    ) -> Self {
        let cameras = cameras.into_iter().filter(|camera| camera.enabled && camera.substream().is_some()).collect();
        Self { db, cameras, media, scene, activity, bus, settings }
    }

    /// Starts a watch on every camera when the home becomes guarded and stops them when it's disarmed, until `stop`.
    pub async fn run(&self, mut stop: watch::Receiver<bool>) {
        let mut watches: HashMap<String, Supervised> = HashMap::new();
        let mut interval = tokio::time::interval(MODE_CHECK);
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                _ = stop.changed() => break,
            }
            let guarded = match self.guarded().await {
                Ok(guarded) => guarded,
                Err(error) => {
                    tracing::error!("Motion detection can't read the guard's mode: {error}");
                    continue;
                }
            };
            if !guarded {
                if !watches.is_empty() {
                    tracing::info!("Motion detection stops");
                }
                for task in watches.drain().filter_map(|(_, watch)| watch.task) {
                    task.abort();
                }
                continue;
            }
            let now = now_ms();
            for camera in &self.cameras {
                let watch = watches.entry(camera.name.clone()).or_default();
                if watch.task.as_ref().is_some_and(|task| task.is_finished()) {
                    watch.task = None;
                    watch.next_start = watch.retry.next_start(watch.started, now);
                    // The stream broke: a camera that rebooted turns through its self-test, so its view may differ.
                    self.scene.changed(&camera.name);
                }
                if watch.task.is_some() || now < watch.next_start {
                    continue;
                }
                if watch.retry.failures == 0 {
                    tracing::info!(camera = camera.name, "Motion detection starts");
                }
                watch.started = now;
                watch.task = Some(tokio::spawn(watch_camera(
                    camera.clone(),
                    self.media.clone(),
                    self.scene.subscribe(),
                    self.activity.clone(),
                    self.bus.clone(),
                    self.settings.clone(),
                )));
            }
        }
        for task in watches.drain().filter_map(|(_, watch)| watch.task) {
            task.abort();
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

/// One camera's watch and its restarts.
#[derive(Default)]
struct Supervised {
    task: Option<JoinHandle<()>>,
    started: i64,
    next_start: i64,
    retry: Retry,
}

/// Reads one camera's frames until its stream ends.
async fn watch_camera(
    camera: Camera,
    media: Arc<Media>,
    mut scene: broadcast::Receiver<String>,
    activity: Activity,
    bus: EventSender,
    settings: MotionSettings,
) {
    let stream = camera.substream().expect("only cameras with a substream are watched").to_owned();
    let mut frames = match media.frames(&stream, settings.fps, settings.width, settings.height) {
        Ok(frames) => frames,
        Err(error) => {
            tracing::error!(camera = camera.name, "{error}");
            return;
        }
    };
    let mut watch = Watch::new(&camera, &settings);
    loop {
        tokio::select! {
            frame = frames.next() => {
                let Some(frame) = frame else {
                    tracing::warn!(camera = camera.name, "The substream ended: motion detection tries again");
                    return;
                };
                let events = watch.frame(&frame, now_ms());
                if watch.moving {
                    activity.moved(&camera.name);
                }
                for event in events {
                    if bus.send(event).await.is_err() {
                        return;
                    }
                }
            }
            changed = scene.recv() => match changed {
                Ok(name) if name == camera.name => watch.settle(now_ms()),
                Ok(_) => {}
                Err(broadcast::error::RecvError::Lagged(_)) => watch.settle(now_ms()),
                Err(broadcast::error::RecvError::Closed) => {}
            },
        }
    }
}

/// One camera's state: its background, and how long each zone has moved.
struct Watch {
    camera: String,
    settings: MotionSettings,
    layout: Layout,
    /// The zone of each area of the layout, the rest of the picture last.
    zones: Vec<Option<String>>,
    background: Option<Background>,
    /// No motion events until then: the picture calms down after a light change or a turn.
    settle_until: i64,
    /// Frames in a row each zone has moved.
    streak: HashMap<Option<String>, u32>,
    /// When each zone sent its last event.
    last_event: HashMap<Option<String>, i64>,
    /// The last frame moved in some zone for `frames` in a row, whether or not it raised an event.
    moving: bool,
}

impl Watch {
    fn new(camera: &Camera, settings: &MotionSettings) -> Self {
        let mut named: Vec<String> = Vec::new();
        let mut rects: Vec<Vec<Rect>> = Vec::new();
        for (zone, rect) in &camera.areas {
            match named.iter().position(|name| name == zone) {
                Some(index) => rects[index].push(*rect),
                None => {
                    named.push(zone.clone());
                    rects.push(vec![*rect]);
                }
            }
        }
        // The rest of the picture belongs to the first zone no area names.
        let rest = camera.zones.iter().find(|zone| !named.contains(zone)).cloned();
        let layout = Layout::new(settings.width as usize, settings.height as usize, &camera.mask, &rects);
        let mut zones: Vec<Option<String>> = named.into_iter().map(Some).collect();
        zones.push(rest);
        Self {
            camera: camera.name.clone(),
            settings: settings.clone(),
            layout,
            zones,
            background: None,
            settle_until: 0,
            streak: HashMap::new(),
            last_event: HashMap::new(),
            moving: false,
        }
    }

    /// The camera turned or its view changed: the next frame is the new background.
    fn settle(&mut self, now: i64) {
        self.background = None;
        self.settle_until = now + self.settings.settle_ms;
        self.streak.clear();
        tracing::info!(camera = self.camera, "The view changed: the motion detector learns it anew");
    }

    /// Compares a frame and returns the events it raises.
    fn frame(&mut self, frame: &[u8], now: i64) -> Vec<Event> {
        self.moving = false;
        let Some(background) = &mut self.background else {
            self.background = Some(Background::new(frame));
            self.settle_until = self.settle_until.max(now + self.settings.settle_ms);
            return Vec::new();
        };
        let difference = background.compare(frame, &self.layout, self.settings.pixel_threshold);
        if difference.changed > 0.005 {
            let most = difference.areas.iter().copied().fold(0.0, f64::max);
            tracing::debug!(
                camera = self.camera,
                changed = format!("{:.1} %", difference.changed * 100.0),
                brightness = format!("{:+.0} %", difference.brightness * 100.0),
                most_moved = format!("{:.1} %", most * 100.0),
                "Frame"
            );
        }
        if difference.changed >= self.settings.light_change || difference.brightness.abs() >= LIGHT_BRIGHTNESS {
            // Most of the picture at once, or all of it brighter or darker: the light or the exposure. Take it as the
            // background and wait.
            if now >= self.settle_until {
                tracing::info!(
                    camera = self.camera,
                    changed = format!("{:.0} %", difference.changed * 100.0),
                    brightness = format!("{:+.0} %", difference.brightness * 100.0),
                    "Light change: no motion"
                );
            }
            background.reset(frame);
            self.settle_until = now + self.settings.settle_ms;
            self.streak.clear();
            return Vec::new();
        }
        if now < self.settle_until {
            background.learn(frame, &difference.mask, LEARN_SETTLING, LEARN_SETTLING);
            return Vec::new();
        }
        background.learn(frame, &difference.mask, LEARN, LEARN_MOVING);
        let mut moved: HashMap<Option<String>, (u64, u64)> = HashMap::new();
        for (area, share) in difference.areas.iter().enumerate() {
            let pixels = u64::from(self.layout.pixels_in(area));
            let entry = moved.entry(self.zones[area].clone()).or_default();
            entry.0 += (share * pixels as f64).round() as u64;
            entry.1 += pixels;
        }
        let mut events = Vec::new();
        for (zone, (moving, pixels)) in moved {
            let share = if pixels == 0 { 0.0 } else { moving as f64 / pixels as f64 };
            let streak = self.streak.entry(zone.clone()).or_default();
            if share < self.settings.min_area {
                *streak = 0;
                continue;
            }
            *streak += 1;
            if *streak < self.settings.frames {
                continue;
            }
            self.moving = true;
            if self.last_event.get(&zone).is_some_and(|&last| now - last < self.settings.repeat_ms) {
                continue;
            }
            self.last_event.insert(zone.clone(), now);
            let place = zone.as_deref().map_or_else(|| "the picture".to_owned(), |zone| format!("zone {zone}"));
            events.push(Event {
                source: "motion".into(),
                camera: Some(self.camera.clone()),
                zone,
                kind: EventKind::Motion,
                // Grows with the area: 1 at four times the least area.
                confidence: (share / (4.0 * self.settings.min_area)).clamp(0.25, 1.0) as f32,
                at: now,
                severity: Severity::Info,
                detail: Some(format!("{:.1} % of {place} moved", share * 100.0)),
                picture: None,
            });
        }
        events
    }
}
