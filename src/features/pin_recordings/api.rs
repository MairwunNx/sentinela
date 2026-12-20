use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use serde::{Deserialize, Serialize};

use super::action::PinRecordings;
use crate::entities::audit::Actor;
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct PinRequest {
    /// Milliseconds since the Unix epoch.
    from: i64,
    to: i64,
    camera: Option<String>,
}

#[derive(Serialize)]
pub struct PinBody {
    pinned: u64,
}

/// `POST /local/recordings/pin` with `{"from": …, "to": …, "camera": "hallway"}`, the camera optional.
pub async fn handle(
    State(pin_recordings): State<Arc<PinRecordings>>,
    body: Result<Json<PinRequest>, JsonRejection>,
) -> Result<Json<PinBody>, AppError> {
    let Json(request) = body.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let pinned = pin_recordings.run(request.from, request.to, request.camera.as_deref(), Actor::Local).await?;
    Ok(Json(PinBody { pinned }))
}
