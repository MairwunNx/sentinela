use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use super::action::PauseAlerts;
use crate::entities::audit::Actor;
use crate::entities::session::{Role, SignedIn};
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct PauseRequest {
    minutes: u32,
}

#[derive(Serialize)]
pub struct PauseBody {
    pause_until: Option<i64>,
}

/// `POST /local/pause` with `{"minutes": 30}`, or 0 to end the pause. The machine itself acts as an admin.
pub async fn handle(
    State(pause_alerts): State<Arc<PauseAlerts>>,
    request: Result<Json<PauseRequest>, JsonRejection>,
) -> Result<Json<PauseBody>, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let state = pause_alerts.run(Actor::Local, Role::Admin, request.minutes, None).await?;
    Ok(Json(PauseBody { pause_until: state.pause_until }))
}

/// `POST /api/mode/pause`, the same body.
pub async fn handle_web(
    State(pause_alerts): State<Arc<PauseAlerts>>,
    Extension(signed_in): Extension<SignedIn>,
    request: Result<Json<PauseRequest>, JsonRejection>,
) -> Result<Json<PauseBody>, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let state = pause_alerts.run(Actor::Web, signed_in.role, request.minutes, None).await?;
    Ok(Json(PauseBody { pause_until: state.pause_until }))
}
