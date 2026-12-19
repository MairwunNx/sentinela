use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use serde::Deserialize;

use super::action::{Report, ReportEvent};
use crate::shared::infra::events::EventKind;
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventRequest {
    kind: EventKind,
    camera: Option<String>,
    zone: Option<String>,
    confidence: Option<f32>,
}

/// `POST /local/events` with `{"kind": "person", "camera": "hallway", "zone": "entry"}`.
pub async fn handle(
    State(report_event): State<Arc<ReportEvent>>,
    request: Result<Json<EventRequest>, JsonRejection>,
) -> Result<StatusCode, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    report_event.run(Report { kind: request.kind, camera: request.camera, zone: request.zone, confidence: request.confidence }).await?;
    Ok(StatusCode::ACCEPTED)
}
