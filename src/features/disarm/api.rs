use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use super::action::Disarm;
use crate::entities::audit::Actor;
use crate::shared::lib::errors::AppError;

#[derive(Serialize)]
pub struct DisarmedBody {
    mode: &'static str,
}

/// `POST /local/disarm`.
pub async fn handle(State(disarm): State<Arc<Disarm>>) -> Result<Json<DisarmedBody>, AppError> {
    let state = disarm.run(Actor::Local).await?;
    Ok(Json(DisarmedBody { mode: state.mode.as_str() }))
}
