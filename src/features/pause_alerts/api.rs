use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use serde::{Deserialize, Serialize};

use super::action::PauseAlerts;
use crate::entities::audit::Actor;
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct PauseRequest {
    minutes: u32,
}

#[derive(Serialize)]
pub struct PauseBody {
    pause_until: Option<i64>,
}

/// `POST /local/pause` with `{"minutes": 30}`, or 0 to end the pause.
pub async fn handle(
    State(pause_alerts): State<Arc<PauseAlerts>>,
    request: Result<Json<PauseRequest>, JsonRejection>,
) -> Result<Json<PauseBody>, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let state = pause_alerts.run(Actor::Local, request.minutes).await?;
    Ok(Json(PauseBody { pause_until: state.pause_until }))
}
