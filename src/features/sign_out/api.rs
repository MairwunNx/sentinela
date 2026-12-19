use std::sync::Arc;

use axum::Extension;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::action::SignOut;
use crate::entities::session::SignedIn;
use crate::shared::api::cookies;
use crate::shared::lib::errors::AppError;

/// `POST /api/auth/sign-out`: ends the session and drops the cookie.
pub async fn handle(State(sign_out): State<Arc<SignOut>>, Extension(signed_in): Extension<SignedIn>) -> Result<Response, AppError> {
    sign_out.run(&signed_in).await?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookies::clear(cookies::SESSION))]).into_response())
}
