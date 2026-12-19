use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};

use super::action::ListIncidents;
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct IncidentsQuery {
    before: Option<i64>,
    limit: Option<i64>,
}

#[derive(Serialize)]
pub struct IncidentBody {
    id: i64,
    opened_at: i64,
    closed_at: Option<i64>,
    severity: String,
    status: String,
    summary: Option<String>,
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
            .map(|row| IncidentBody {
                id: row.id,
                opened_at: row.opened_at,
                closed_at: row.closed_at,
                severity: row.severity,
                status: row.status,
                summary: row.summary,
            })
            .collect(),
    ))
}
