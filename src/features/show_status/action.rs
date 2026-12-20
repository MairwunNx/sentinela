use std::sync::Arc;

use crate::entities::link::{LinkBoard, Target};
use crate::entities::segment::{Usage, UsageBoard};
use crate::shared::lib::time::now_ms;

/// One camera's link as the web app shows it.
#[derive(Debug, Clone)]
pub struct CameraStatus {
    pub name: String,
    /// Whether its RTSP port took a connection at the last check. None before the first one.
    pub rtsp_up: Option<bool>,
    /// Seconds since the last new video packet and sound, none when none came since the start.
    pub frame_age_s: Option<f64>,
    pub sound_age_s: Option<f64>,
    /// Since when the link check counts the camera lost, with an alert sent while guarded.
    pub lost_since: Option<i64>,
}

/// The router at the far end of the tunnel.
#[derive(Debug, Clone)]
pub struct RouterStatus {
    pub up: Option<bool>,
    pub round_trip_ms: Option<f64>,
    pub lost_since: Option<i64>,
}

/// What the recordings take against their limits.
#[derive(Debug, Clone)]
pub struct StorageStatus {
    /// None before the storage's first pass.
    pub usage: Option<Usage>,
    pub budget_bytes: i64,
    pub queue_limit_bytes: i64,
}

/// The home at a glance.
#[derive(Debug, Clone)]
pub struct Status {
    pub cameras: Vec<CameraStatus>,
    /// None when no router is checked.
    pub router: Option<RouterStatus>,
    /// Since when every camera and the router are lost: no link or no power at home.
    pub home_lost_since: Option<i64>,
    /// Whether the streams are open, so frames are due.
    pub streaming: bool,
    pub storage: StorageStatus,
}

/// Shows each camera's link, the tunnel's latency, and how full the recordings' budget is, from what the link check
/// and the storage keep in memory: no database, no camera, and every role may see it.
pub struct ShowStatus {
    link: Arc<LinkBoard>,
    usage: Arc<UsageBoard>,
    budget_bytes: i64,
    queue_limit_bytes: i64,
}

impl ShowStatus {
    pub fn new(link: Arc<LinkBoard>, usage: Arc<UsageBoard>, budget_bytes: i64, queue_limit_bytes: i64) -> Self {
        Self { link, usage, budget_bytes, queue_limit_bytes }
    }

    pub fn run(&self) -> Status {
        let link = self.link.read();
        let now = now_ms();
        let age = |at: Option<i64>| at.map(|at| (now - at).max(0) as f64 / 1000.0);
        let lost = |target: &Target| link.outages.iter().find(|outage| &outage.target == target).map(|outage| outage.since);
        Status {
            cameras: link
                .cameras
                .iter()
                .map(|camera| CameraStatus {
                    name: camera.name.clone(),
                    rtsp_up: camera.rtsp_up,
                    frame_age_s: age(camera.last_video),
                    sound_age_s: age(camera.last_audio),
                    lost_since: lost(&Target::Camera(camera.name.clone())),
                })
                .collect(),
            router: link.router.as_ref().map(|router| RouterStatus {
                up: router.up,
                round_trip_ms: router.round_trip_ms,
                lost_since: lost(&Target::Router),
            }),
            home_lost_since: lost(&Target::Home),
            streaming: link.streams_since.is_some(),
            storage: StorageStatus { usage: self.usage.read(), budget_bytes: self.budget_bytes, queue_limit_bytes: self.queue_limit_bytes },
        }
    }
}
