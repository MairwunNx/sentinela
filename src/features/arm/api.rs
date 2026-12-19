use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use super::action::Arm;
use crate::entities::audit::Actor;
use crate::shared::lib::errors::AppError;

#[derive(Serialize)]
pub struct ArmedBody {
    mode: &'static str,
    deadline: Option<i64>,
}

/// `POST /local/arm`.
pub async fn handle(State(arm): State<Arc<Arm>>) -> Result<Json<ArmedBody>, AppError> {
    let state = arm.run(Actor::Local).await?;
    Ok(Json(ArmedBody { mode: state.mode.as_str(), deadline: state.deadline }))
}
