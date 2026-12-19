use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use super::action::ShowAlarmTriggers;
use crate::shared::lib::errors::AppError;

#[derive(Serialize)]
pub struct TriggersBody {
    triggers: Vec<&'static str>,
    /// `config` or `saved`.
    source: &'static str,
}

/// `GET /local/triggers`.
pub async fn handle(State(show_alarm_triggers): State<Arc<ShowAlarmTriggers>>) -> Result<Json<TriggersBody>, AppError> {
    let triggers = show_alarm_triggers.run().await?;
    Ok(Json(TriggersBody {
        triggers: triggers.kinds.iter().map(|kind| kind.as_str()).collect(),
        source: if triggers.saved { "saved" } else { "config" },
    }))
}
