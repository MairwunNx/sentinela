use std::sync::Arc;

use axum::extract::State;
use axum::{Extension, Json};
use serde::Serialize;

use super::action::Arm;
use crate::entities::audit::Actor;
use crate::entities::session::{Role, SignedIn};
use crate::shared::lib::errors::AppError;

#[derive(Serialize)]
pub struct ArmedBody {
    mode: &'static str,
    deadline: Option<i64>,
}

/// `POST /local/arm`: the machine itself acts as an admin.
pub async fn handle(State(arm): State<Arc<Arm>>) -> Result<Json<ArmedBody>, AppError> {
    let state = arm.run(Actor::Local, Role::Admin).await?;
    Ok(Json(ArmedBody { mode: state.mode.as_str(), deadline: state.deadline }))
}

/// `POST /api/mode/arm`.
pub async fn handle_web(State(arm): State<Arc<Arm>>, Extension(signed_in): Extension<SignedIn>) -> Result<Json<ArmedBody>, AppError> {
    let state = arm.run(Actor::Web, signed_in.role).await?;
    Ok(Json(ArmedBody { mode: state.mode.as_str(), deadline: state.deadline }))
}
