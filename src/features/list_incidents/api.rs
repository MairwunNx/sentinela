use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};

use super::action::{ListIncidents, Listed};
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct IncidentsQuery {
    before: Option<i64>,
    limit: Option<i64>,
}

#[derive(Serialize)]
pub struct ClipBody {
    camera: String,
    stream: String,
    from: i64,
    to: i64,
}

#[derive(Serialize)]
pub struct StillBody {
    id: i64,
    camera: String,
    at: i64,
}

#[derive(Serialize)]
pub struct IncidentBody {
    id: i64,
    kind: &'static str,
    opened_at: i64,
    last_at: i64,
    closed_at: Option<i64>,
    severity: String,
    status: String,
    summary: Option<String>,
    cameras: Vec<String>,
    clips: Vec<ClipBody>,
    /// Each opens at `/api/stills/{id}`.
    stills: Vec<StillBody>,
    acked_at: Option<i64>,
    acked_by: Option<String>,
    disarmed_at: Option<i64>,
    disarmed_by: Option<String>,
}

/// `GET /api/incidents?before=<opened_at>&limit=20`.
pub async fn handle(
    State(list_incidents): State<Arc<ListIncidents>>,
    query: Result<Query<IncidentsQuery>, QueryRejection>,
) -> Result<Json<Vec<IncidentBody>>, AppError> {
    let Query(query) = query.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let rows = list_incidents.run(query.before, query.limit).await?;
    Ok(Json(
        rows.into_iter()
            .map(|Listed { incident, clips, stills }| IncidentBody {
                id: incident.id,
                kind: incident.kind.as_str(),
                opened_at: incident.opened_at,
                last_at: incident.last_at,
                closed_at: incident.closed_at,
                severity: incident.severity,
                status: incident.status,
                summary: incident.summary,
                cameras: incident.cameras,
                clips: clips
                    .into_iter()
                    .map(|clip| ClipBody { camera: clip.camera, stream: clip.stream, from: clip.from_at, to: clip.to_at })
                    .collect(),
                stills: stills.into_iter().map(|still| StillBody { id: still.id, camera: still.camera, at: still.taken_at }).collect(),
                acked_at: incident.acked_at,
                acked_by: incident.acked_by,
                disarmed_at: incident.disarmed_at,
                disarmed_by: incident.disarmed_by,
            })
            .collect(),
    ))
}
