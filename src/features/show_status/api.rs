use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use super::action::ShowStatus;

#[derive(Serialize)]
pub struct StatusBody {
    cameras: Vec<CameraBody>,
    router: Option<RouterBody>,
    /// Milliseconds since the Unix epoch, as every time here.
    home_lost_since: Option<i64>,
    streaming: bool,
    storage: StorageBody,
}

#[derive(Serialize)]
pub struct CameraBody {
    name: String,
    rtsp_up: Option<bool>,
    frame_age_s: Option<f64>,
    sound_age_s: Option<f64>,
    lost_since: Option<i64>,
}

#[derive(Serialize)]
pub struct RouterBody {
    up: Option<bool>,
    round_trip_ms: Option<f64>,
    lost_since: Option<i64>,
}

#[derive(Serialize)]
pub struct StorageBody {
    /// Null before the storage's first pass, a few seconds after the start.
    stored_bytes: Option<i64>,
    queued_bytes: Option<i64>,
    bucket_up: Option<bool>,
    budget_bytes: i64,
    queue_limit_bytes: i64,
    measured_at: Option<i64>,
}

/// `GET /api/status`: each camera's link, the router's round trip in the tunnel, and the recordings' budget.
pub async fn handle(State(show_status): State<Arc<ShowStatus>>) -> Json<StatusBody> {
    let status = show_status.run();
    let usage = status.storage.usage;
    Json(StatusBody {
        cameras: status
            .cameras
            .into_iter()
            .map(|camera| CameraBody {
                name: camera.name,
                rtsp_up: camera.rtsp_up,
                frame_age_s: camera.frame_age_s,
                sound_age_s: camera.sound_age_s,
                lost_since: camera.lost_since,
            })
            .collect(),
        router: status.router.map(|router| RouterBody {
            up: router.up,
            round_trip_ms: router.round_trip_ms,
            lost_since: router.lost_since,
        }),
        home_lost_since: status.home_lost_since,
        streaming: status.streaming,
        storage: StorageBody {
            stored_bytes: usage.map(|usage| usage.stored_bytes),
            queued_bytes: usage.map(|usage| usage.queued_bytes),
            bucket_up: usage.and_then(|usage| usage.bucket_up),
            budget_bytes: status.storage.budget_bytes,
            queue_limit_bytes: status.storage.queue_limit_bytes,
            measured_at: usage.map(|usage| usage.at),
        },
    })
}
