use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};

use super::action::{Part, ServeSegment};
use crate::shared::lib::errors::AppError;

/// `GET /api/recordings/segments/{id}`: a recorded piece as fragmented MP4. A segment never changes, so the browser
/// keeps it for a day.
pub async fn handle(State(serve_segment): State<Arc<ServeSegment>>, Path(id): Path<i64>) -> Result<Response, AppError> {
    respond(serve_segment.run(id, Part::Media).await?)
}

/// `GET /api/recordings/segments/{id}/init`: the init that plays in front of it.
pub async fn handle_init(State(serve_segment): State<Arc<ServeSegment>>, Path(id): Path<i64>) -> Result<Response, AppError> {
    respond(serve_segment.run(id, Part::Init).await?)
}

fn respond(bytes: Vec<u8>) -> Result<Response, AppError> {
    Ok(([(header::CONTENT_TYPE, "video/mp4"), (header::CACHE_CONTROL, "private, max-age=86400, immutable")], bytes).into_response())
}
