use std::sync::Arc;

use axum::Extension;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use super::action::TakeSnapshot;
use crate::entities::audit::Actor;
use crate::entities::session::SignedIn;
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct SnapshotQuery {
    #[serde(default)]
    sub: bool,
}

/// `GET /api/cameras/{name}/snapshot?sub=true`: a JPEG, never cached.
pub async fn handle(
    State(take_snapshot): State<Arc<TakeSnapshot>>,
    Extension(signed_in): Extension<SignedIn>,
    Path(name): Path<String>,
    Query(query): Query<SnapshotQuery>,
) -> Result<Response, AppError> {
    let jpeg = take_snapshot.run(Actor::Web, &signed_in.user_id.to_string(), &name, query.sub).await?;
    Ok(([(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "no-store")], jpeg).into_response())
}
