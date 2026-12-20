use std::sync::Arc;

use axum::extract::State;
use axum::{Extension, Json};
use serde::Serialize;

use super::action::Disarm;
use crate::entities::audit::Actor;
use crate::entities::session::{Role, SignedIn};
use crate::shared::lib::errors::AppError;

#[derive(Serialize)]
pub struct DisarmedBody {
    mode: &'static str,
}

/// `POST /local/disarm`: the machine itself acts as an admin.
pub async fn handle(State(disarm): State<Arc<Disarm>>) -> Result<Json<DisarmedBody>, AppError> {
    let state = disarm.run(Actor::Local, Role::Admin, "local", None).await?;
    Ok(Json(DisarmedBody { mode: state.mode.as_str() }))
}

/// `POST /api/mode/disarm`.
pub async fn handle_web(
    State(disarm): State<Arc<Disarm>>,
    Extension(signed_in): Extension<SignedIn>,
) -> Result<Json<DisarmedBody>, AppError> {
    let who = signed_in.username.map_or_else(|| signed_in.user_id.to_string(), |name| format!("@{name}"));
    let state = disarm.run(Actor::Web, signed_in.role, &who, None).await?;
    Ok(Json(DisarmedBody { mode: state.mode.as_str() }))
}
