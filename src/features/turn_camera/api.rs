use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;

use super::action::{Direction, Turn, TurnCamera};
use crate::entities::audit::Actor;
use crate::entities::session::SignedIn;
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DirectionBody {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Deserialize)]
pub struct TurnBody {
    direction: DirectionBody,
}

/// `POST /api/cameras/{name}/turn/{how}`: `step` and `move` take `{"direction": "left"}` (right, up, down), `stop`
/// takes nothing. A move lasts 1.5 s unless repeated. 204 when the camera took it, 503 with the reason when it
/// didn't answer or refused.
pub async fn handle(
    State(turn_camera): State<Arc<TurnCamera>>,
    Extension(signed_in): Extension<SignedIn>,
    Path((name, how)): Path<(String, String)>,
    body: Option<Json<TurnBody>>,
) -> Result<StatusCode, AppError> {
    let direction = body.map(|Json(body)| match body.direction {
        DirectionBody::Left => Direction::Left,
        DirectionBody::Right => Direction::Right,
        DirectionBody::Up => Direction::Up,
        DirectionBody::Down => Direction::Down,
    });
    let need_direction = || AppError::InvalidInput("send {\"direction\": \"left\"}, or right, up, down".into());
    let turn = match how.as_str() {
        "step" => Turn::Step(direction.ok_or_else(need_direction)?),
        "move" => Turn::Move(direction.ok_or_else(need_direction)?),
        "stop" => Turn::Stop,
        _ => return Err(AppError::NotFound("no such endpoint: step, move, or stop".into())),
    };
    turn_camera.run(Actor::Web, signed_in.role, &signed_in.user_id.to_string(), &name, turn).await?;
    Ok(StatusCode::NO_CONTENT)
}
