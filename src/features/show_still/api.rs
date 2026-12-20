use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};

use super::action::ShowStill;
use crate::shared::lib::errors::AppError;

/// `GET /api/stills/{id}`: a JPEG. A still never changes, so the browser keeps it for a day.
pub async fn handle(State(show_still): State<Arc<ShowStill>>, Path(id): Path<i64>) -> Result<Response, AppError> {
    let jpeg = show_still.run(id).await?;
    Ok(([(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "private, max-age=86400, immutable")], jpeg).into_response())
}
