use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use super::action::ExportClip;
use crate::entities::audit::Actor;
use crate::entities::session::SignedIn;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::utc_stamp;

#[derive(Deserialize)]
pub struct ClipQuery {
    /// Milliseconds since the Unix epoch.
    from: i64,
    to: i64,
}

/// `GET /api/cameras/{name}/clip?from=…&to=…`: an MP4 to download, never cached. `X-Sentinela-Stream` says
/// whether it is the main stream or the substream.
pub async fn handle(
    State(export_clip): State<Arc<ExportClip>>,
    Extension(signed_in): Extension<SignedIn>,
    Path(name): Path<String>,
    query: Result<Query<ClipQuery>, QueryRejection>,
) -> Result<Response, AppError> {
    let Query(query) = query.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let clip = export_clip.run(Actor::Web, &signed_in.user_id.to_string(), &name, query.from, query.to).await?;
    let disposition = format!("attachment; filename=\"{name}-{}.mp4\"", utc_stamp(clip.from));
    Ok((
        [
            (header::CONTENT_TYPE, "video/mp4".to_owned()),
            (header::CACHE_CONTROL, "no-store".to_owned()),
            (header::CONTENT_DISPOSITION, disposition),
            (header::HeaderName::from_static("x-sentinela-stream"), clip.stream.as_str().to_owned()),
            (header::HeaderName::from_static("x-sentinela-span"), format!("{}-{}", clip.from, clip.to)),
        ],
        clip.bytes,
    )
        .into_response())
}
