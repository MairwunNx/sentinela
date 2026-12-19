use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use super::action::ListCameras;

#[derive(Serialize)]
pub struct CameraBody {
    name: String,
    enabled: bool,
    zones: Vec<String>,
    ptz: bool,
    has_substream: bool,
}

/// `GET /api/cameras`. Never the stream URLs: they carry the cameras' password.
pub async fn handle(State(list_cameras): State<Arc<ListCameras>>) -> Json<Vec<CameraBody>> {
    Json(
        list_cameras
            .run()
            .iter()
            .map(|camera| CameraBody {
                name: camera.name.clone(),
                enabled: camera.enabled,
                zones: camera.zones.clone(),
                ptz: camera.ptz,
                has_substream: camera.sub.is_some(),
            })
            .collect(),
    )
}
