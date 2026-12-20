//! The dead man's switch: which silence counts as a lost link, and what to say when it starts and ends.

use super::super::model::{LinkState, Outage, Target};
use crate::shared::infra::events::Severity;

/// A change worth an event: a target lost, or back.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub target: Target,
    pub lost: bool,
    /// When the outage began: a lost link and its return share it.
    pub since: i64,
    pub severity: Severity,
    pub detail: String,
}

/// Compares what the checks saw with the outages so far. Returns the outages from now on and what to announce.
/// A camera is lost when its RTSP port has refused, or no new frame came while the streams were open, for
/// `lost_ms`. Every camera and the router lost together is one outage of the home, CRITICAL, and the parts it
/// holds are kept silent. One camera, or the router alone, is an event of high severity.
pub fn follow(state: &LinkState, now: i64, lost_ms: i64) -> (Vec<Outage>, Vec<Notice>) {
    let overdue = |since: Option<i64>| since.filter(|since| now - since >= lost_ms);
    let mut lost: Vec<(Target, i64, &'static str)> = Vec::new();
    for camera in &state.cameras {
        let port = overdue(camera.rtsp_down_since);
        let frames = overdue(state.streams_since.map(|from| camera.last_video.map_or(from, |video| video.max(from))));
        let why = if port.is_some() { "its RTSP port doesn't answer" } else { "no frame came" };
        if let Some(since) = port.into_iter().chain(frames).min() {
            lost.push((Target::Camera(camera.name.clone()), since, why));
        }
    }
    let router = state.router.as_ref().map(|router| overdue(router.down_since));
    if let Some(Some(since)) = router {
        lost.push((Target::Router, since, "it doesn't answer a ping in the tunnel"));
    }
    // An outage ends only on proof: the port answers and a new frame came, or the router answers. A fresh start
    // has seen nothing yet, so an outage from before a restart holds until the proof comes.
    for outage in &state.outages {
        if outage.target != Target::Home && !lost.iter().any(|(target, ..)| *target == outage.target) && !is_back(state, outage) {
            lost.push((outage.target.clone(), outage.since, ""));
        }
    }
    let cameras_lost = lost.iter().filter(|(target, ..)| target.camera().is_some()).count();
    let every_camera = !state.cameras.is_empty() && cameras_lost == state.cameras.len();
    let router_lost = lost.iter().any(|(target, ..)| *target == Target::Router);
    let home = every_camera && (state.router.is_none() || router_lost);
    if home {
        let since = lost.iter().map(|(_, since, _)| *since).max().unwrap_or(now);
        lost.push((Target::Home, since, ""));
    }

    let mut outages = Vec::new();
    let mut notices = Vec::new();
    for (target, since, why) in lost {
        if let Some(known) = state.outages.iter().find(|outage| outage.target == target) {
            // A part of the home's outage speaks for itself once the home's outage is over.
            outages.push(Outage { silent: known.silent && home, ..known.clone() });
            continue;
        }
        let silent = home && target != Target::Home;
        if !silent {
            let silence = span(now - since);
            let (severity, detail) = match &target {
                Target::Home => {
                    let what = if state.router.is_some() { "every camera and the router are" } else { "every camera is" };
                    (Severity::Critical, format!("No link or no power at home: {what} silent for {silence}"))
                }
                Target::Camera(name) => (Severity::High, format!("Camera {name} is lost for {silence}: {why}")),
                Target::Router => (Severity::High, format!("The router is lost for {silence}: {why}")),
            };
            notices.push(Notice { target: target.clone(), lost: true, since, severity, detail });
        }
        outages.push(Outage { target, since, silent });
    }
    for outage in &state.outages {
        if outages.iter().any(|kept| kept.target == outage.target) || outage.silent {
            continue;
        }
        let gap = span(now - outage.since);
        let detail = match &outage.target {
            Target::Home => format!("The link home is back after {gap}"),
            Target::Camera(name) => format!("Camera {name} is back after {gap}"),
            Target::Router => format!("The router is back after {gap}"),
        };
        notices.push(Notice { target: outage.target.clone(), lost: false, since: outage.since, severity: Severity::Info, detail });
    }
    (outages, notices)
}

/// Whether a camera or the router has shown it's back since the outage began.
fn is_back(state: &LinkState, outage: &Outage) -> bool {
    match &outage.target {
        Target::Camera(name) => state.cameras.iter().find(|camera| &camera.name == name).is_none_or(|camera| {
            camera.rtsp_up == Some(true) && (state.streams_since.is_none() || camera.last_video.is_some_and(|video| video >= outage.since))
        }),
        Target::Router => state.router.as_ref().is_none_or(|router| router.up == Some(true)),
        Target::Home => true,
    }
}

/// `45 s`, `3 min 5 s`, `2 h 4 min`.
pub fn span(ms: i64) -> String {
    let seconds = ms.max(0) / 1000;
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3600 => format!("{} min {} s", seconds / 60, seconds % 60),
        _ => format!("{} h {} min", seconds / 3600, seconds % 3600 / 60),
    }
}
