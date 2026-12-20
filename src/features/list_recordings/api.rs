use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};

use super::action::ListRecordings;
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct RecordingsQuery {
    camera: Option<String>,
    /// Milliseconds since the Unix epoch.
    from: Option<i64>,
    to: Option<i64>,
}

#[derive(Serialize)]
pub struct RecordingBody {
    camera: String,
    stream: &'static str,
    from: i64,
    to: i64,
    segments: u64,
    bytes: i64,
    pinned: bool,
}

/// `GET /api/recordings?camera=hallway&from=…&to=…`, and the same at `/local/recordings`.
pub async fn handle(
    State(list_recordings): State<Arc<ListRecordings>>,
    query: Result<Query<RecordingsQuery>, QueryRejection>,
) -> Result<Json<Vec<RecordingBody>>, AppError> {
    let Query(query) = query.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let recordings = list_recordings.run(query.camera.as_deref(), query.from, query.to).await?;
    Ok(Json(
        recordings
            .into_iter()
            .map(|recording| RecordingBody {
                camera: recording.camera,
                stream: recording.stream,
                from: recording.from,
                to: recording.to,
                segments: recording.segments,
                bytes: recording.bytes,
                pinned: recording.pinned,
            })
            .collect(),
    ))
}
