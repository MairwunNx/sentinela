use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use super::action::{Change, SetAlarmTriggers};
use crate::entities::audit::Actor;
use crate::entities::session::{Role, SignedIn};
use crate::shared::infra::events::EventKind;
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TriggersRequest {
    triggers: Option<Vec<EventKind>>,
}

#[derive(Serialize)]
pub struct TriggersBody {
    triggers: Vec<&'static str>,
    source: &'static str,
}

/// `PUT /local/triggers` with `{"triggers": ["person", "motion"]}`, or `{"triggers": null}` for the config's set. The
/// machine itself acts as an admin.
pub async fn handle(
    State(set_alarm_triggers): State<Arc<SetAlarmTriggers>>,
    request: Result<Json<TriggersRequest>, JsonRejection>,
) -> Result<Json<TriggersBody>, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let triggers = set_alarm_triggers.run(Actor::Local, Role::Admin, Change::Set(request.triggers)).await?;
    Ok(Json(TriggersBody {
        triggers: triggers.kinds.iter().map(|kind| kind.as_str()).collect(),
        source: if triggers.saved { "saved" } else { "config" },
    }))
}

/// `PUT /api/triggers`, the same body.
pub async fn handle_web(
    State(set_alarm_triggers): State<Arc<SetAlarmTriggers>>,
    Extension(signed_in): Extension<SignedIn>,
    request: Result<Json<TriggersRequest>, JsonRejection>,
) -> Result<Json<TriggersBody>, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let triggers = set_alarm_triggers.run(Actor::Web, signed_in.role, Change::Set(request.triggers)).await?;
    Ok(Json(TriggersBody {
        triggers: triggers.kinds.iter().map(|kind| kind.as_str()).collect(),
        source: if triggers.saved { "saved" } else { "config" },
    }))
}
