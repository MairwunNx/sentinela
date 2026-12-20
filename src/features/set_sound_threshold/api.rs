use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use super::action::{Change, SetSoundThreshold};
use crate::entities::audit::Actor;
use crate::entities::session::{Role, SignedIn};
use crate::shared::lib::errors::AppError;

/// `{"thresholds": {"hallway": 18.5, "terrace": null}}`: null goes back to the config's. Or
/// `{"apply": "suggested"}` for the latest calibration's suggestions.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThresholdsRequest {
    #[serde(default)]
    thresholds: Option<BTreeMap<String, Option<f64>>>,
    #[serde(default)]
    apply: Option<Apply>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Apply {
    Suggested,
}

#[derive(Serialize)]
pub struct ThresholdsBody {
    /// Each camera it changed: its new threshold, or null for the config's.
    thresholds: BTreeMap<String, Option<f64>>,
}

/// `PUT /local/calibration/thresholds`: the machine itself acts as an admin.
pub async fn handle(
    State(set_sound_threshold): State<Arc<SetSoundThreshold>>,
    request: Result<Json<ThresholdsRequest>, JsonRejection>,
) -> Result<Json<ThresholdsBody>, AppError> {
    let change = change(request)?;
    let chosen = set_sound_threshold.run(Actor::Local, Role::Admin, change).await?;
    Ok(Json(ThresholdsBody { thresholds: chosen.into_iter().collect() }))
}

/// `PUT /api/calibration/thresholds`, the same body.
pub async fn handle_web(
    State(set_sound_threshold): State<Arc<SetSoundThreshold>>,
    Extension(signed_in): Extension<SignedIn>,
    request: Result<Json<ThresholdsRequest>, JsonRejection>,
) -> Result<Json<ThresholdsBody>, AppError> {
    let change = change(request)?;
    let chosen = set_sound_threshold.run(Actor::Web, signed_in.role, change).await?;
    Ok(Json(ThresholdsBody { thresholds: chosen.into_iter().collect() }))
}

fn change(request: Result<Json<ThresholdsRequest>, JsonRejection>) -> Result<Change, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    match (request.thresholds, request.apply) {
        (Some(thresholds), None) => Ok(Change::Given(thresholds.into_iter().collect())),
        (None, Some(Apply::Suggested)) => Ok(Change::Suggested),
        _ => Err(AppError::InvalidInput("send thresholds or apply, one of them".into())),
    }
}
