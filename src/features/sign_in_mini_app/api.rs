use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use super::action::SignInMiniApp;
use crate::shared::api::cookies;
use crate::shared::lib::crypto::csrf_token;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignInRequest {
    /// `Telegram.WebApp.initData`, or `tgWebAppData` of the launch URL: the query string as it came.
    init_data: String,
}

#[derive(Serialize)]
pub struct SignedInBody {
    user_id: i64,
    username: Option<String>,
    role: &'static str,
    expires_at: i64,
    csrf: String,
}

/// `POST /api/auth/mini-app` with `{"init_data": "query_id=…&user=…&auth_date=…&hash=…"}`: sets the session cookie.
pub async fn handle(
    State(sign_in): State<Arc<SignInMiniApp>>,
    request: Result<Json<SignInRequest>, JsonRejection>,
) -> Result<Response, AppError> {
    let Json(request) = request.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let opened = sign_in.run(&request.init_data).await?;
    let max_age = (opened.session.expires_at - now_ms()) / 1000;
    let body = SignedInBody {
        user_id: opened.session.user_id,
        username: opened.session.username.clone(),
        role: opened.session.role.as_str(),
        expires_at: opened.session.expires_at,
        csrf: csrf_token(&opened.token),
    };
    Ok(([(header::SET_COOKIE, cookies::set(cookies::SESSION, &opened.token, max_age))], Json(body)).into_response())
}
