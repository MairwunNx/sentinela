use std::sync::Arc;

use axum::extract::{Query, State};
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use super::action::Arm;
use crate::entities::audit::Actor;
use crate::entities::session::{Role, SignedIn};
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct ArmQuery {
    /// Arm even with a camera out of reach.
    #[serde(default)]
    confirm: bool,
}

#[derive(Serialize)]
pub struct ArmedBody {
    mode: &'static str,
    deadline: Option<i64>,
}

/// `POST /local/arm`, or `POST /local/arm?confirm=true` to arm with a camera out of reach: the machine itself acts
/// as an admin.
pub async fn handle(State(arm): State<Arc<Arm>>, Query(query): Query<ArmQuery>) -> Result<Json<ArmedBody>, AppError> {
    let state = arm.run(Actor::Local, Role::Admin, query.confirm).await?;
    Ok(Json(ArmedBody { mode: state.mode.as_str(), deadline: state.deadline }))
}

/// `POST /api/mode/arm`, or `POST /api/mode/arm?confirm=true` to arm with a camera out of reach.
pub async fn handle_web(
    State(arm): State<Arc<Arm>>,
    Extension(signed_in): Extension<SignedIn>,
    Query(query): Query<ArmQuery>,
) -> Result<Json<ArmedBody>, AppError> {
    let state = arm.run(Actor::Web, signed_in.role, query.confirm).await?;
    Ok(Json(ArmedBody { mode: state.mode.as_str(), deadline: state.deadline }))
}
