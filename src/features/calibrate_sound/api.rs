use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use super::action::{CalibrateSound, Started};
use crate::entities::audit::Actor;
use crate::entities::session::{Role, SignedIn};
use crate::shared::lib::errors::AppError;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct CalibrateRequest {
    minutes: Option<u32>,
}

#[derive(Serialize)]
pub struct StartedBody {
    started_at: i64,
    ends_at: i64,
    cameras: Vec<String>,
}

impl From<Started> for StartedBody {
    fn from(started: Started) -> Self {
        Self { started_at: started.started_at, ends_at: started.ends_at, cameras: started.cameras }
    }
}

/// `POST /local/calibration` with `{"minutes": 30}` or no body: the machine itself acts as an admin.
pub async fn handle(
    State(calibrate_sound): State<Arc<CalibrateSound>>,
    request: Result<Json<CalibrateRequest>, JsonRejection>,
) -> Result<Json<StartedBody>, AppError> {
    let request = body(request)?;
    Ok(Json(calibrate_sound.run(Actor::Local, Role::Admin, request.minutes).await?.into()))
}

/// `POST /api/calibration`, the same body.
pub async fn handle_web(
    State(calibrate_sound): State<Arc<CalibrateSound>>,
    Extension(signed_in): Extension<SignedIn>,
    request: Result<Json<CalibrateRequest>, JsonRejection>,
) -> Result<Json<StartedBody>, AppError> {
    let request = body(request)?;
    Ok(Json(calibrate_sound.run(Actor::Web, signed_in.role, request.minutes).await?.into()))
}

/// No body at all means the default minutes.
fn body(request: Result<Json<CalibrateRequest>, JsonRejection>) -> Result<CalibrateRequest, AppError> {
    match request {
        Ok(Json(request)) => Ok(request),
        Err(JsonRejection::MissingJsonContentType(_)) => Ok(CalibrateRequest::default()),
        Err(error) => Err(AppError::InvalidInput(error.body_text())),
    }
}
