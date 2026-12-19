use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use super::action::{Callback, FinishBrowserSignIn};
use crate::shared::api::cookies;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;
use crate::shared::lib::url::percent_encode;

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// `GET /api/auth/telegram/callback?code=…&state=…`: Telegram sends the browser here. On success the session
/// cookie is set and the browser goes to the web app, otherwise back to the sign-in page with the reason.
pub async fn handle(State(finish): State<Arc<FinishBrowserSignIn>>, headers: HeaderMap, Query(query): Query<CallbackQuery>) -> Response {
    let kept = cookies::read(&headers, cookies::LOGIN).unwrap_or_default();
    let (kept_state, verifier) = kept.split_once('.').unwrap_or_default();
    let result = match (&query.code, &query.state, &query.error) {
        (_, _, Some(error)) => Err(AppError::Unauthorized(format!("Telegram refused the sign-in: {error}"))),
        (Some(code), Some(state), None) => finish.run(Callback { code, state, kept_state, verifier }).await,
        _ => Err(AppError::InvalidInput("the callback lacks code or state".into())),
    };
    let clear = (header::SET_COOKIE, cookies::clear(cookies::LOGIN));
    match result {
        Ok(opened) => {
            let max_age = (opened.session.expires_at - now_ms()) / 1000;
            let session = (header::SET_COOKIE, cookies::set(cookies::SESSION, &opened.token, max_age));
            (StatusCode::SEE_OTHER, [(header::LOCATION, "/".to_owned())], [clear, session]).into_response()
        }
        Err(error) => {
            let location = format!("/?login_error={}", percent_encode(&error.to_string()));
            (StatusCode::SEE_OTHER, [(header::LOCATION, location)], [clear]).into_response()
        }
    }
}
