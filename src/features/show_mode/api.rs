use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use super::action::ShowMode;
use crate::shared::lib::errors::AppError;

#[derive(Serialize)]
pub struct ModeBody {
    mode: &'static str,
    since: i64,
    deadline: Option<i64>,
    pause_until: Option<i64>,
    trigger: Option<String>,
}

/// `GET /local/mode`.
pub async fn handle(State(show_mode): State<Arc<ShowMode>>) -> Result<Json<ModeBody>, AppError> {
    let state = show_mode.run().await?;
    Ok(Json(ModeBody {
        mode: state.mode.as_str(),
        since: state.since,
        deadline: state.deadline,
        pause_until: state.pause_until,
        trigger: state.trigger,
    }))
}
