use std::sync::Arc;

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::action::BeginBrowserSignIn;
use crate::shared::api::cookies;
use crate::shared::lib::url::percent_encode;

/// Ten minutes to finish the sign-in on Telegram's page.
const LOGIN_TTL_S: i64 = 600;

/// `GET /api/auth/telegram`: off to Telegram's sign-in page, with the state and the verifier in a cookie. When the
/// sign-in in a browser is off, back to the sign-in page with the reason.
pub async fn handle(State(begin): State<Arc<BeginBrowserSignIn>>) -> Response {
    match begin.run() {
        Ok(started) => {
            let cookie = cookies::set(cookies::LOGIN, &format!("{}.{}", started.state, started.verifier), LOGIN_TTL_S);
            (StatusCode::SEE_OTHER, [(header::LOCATION, started.url)], [(header::SET_COOKIE, cookie)]).into_response()
        }
        Err(error) => {
            let location = format!("/?login_error={}", percent_encode(&error.to_string()));
            (StatusCode::SEE_OTHER, [(header::LOCATION, location)]).into_response()
        }
    }
}
