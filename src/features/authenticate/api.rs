use std::sync::Arc;

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::action::Authenticate;
use crate::shared::api::{cookies, web};
use crate::shared::lib::errors::AppError;

/// The API's guard: a request without a live session gets 401, one with it carries [SignedIn] to its handler.
///
/// [SignedIn]: crate::entities::session::SignedIn
pub async fn require_session(State(authenticate): State<Arc<Authenticate>>, mut request: Request, next: Next) -> Response {
    let token = cookies::read(request.headers(), cookies::SESSION);
    let signed_in = match token {
        Some(token) => authenticate.run(&token).await,
        None => Err(AppError::Unauthorized("sign in first".into())),
    };
    match signed_in {
        Ok(signed_in) => {
            request.extensions_mut().insert(signed_in);
            next.run(request).await
        }
        Err(error) => error.into_response(),
    }
}

/// The site's guard: without a live session every path gets the sign-in page and nothing of the web app.
pub async fn gate_site(State(authenticate): State<Arc<Authenticate>>, request: Request, next: Next) -> Response {
    let token = cookies::read(request.headers(), cookies::SESSION);
    let signed_in = match token {
        Some(token) => authenticate.run(&token).await.is_ok(),
        None => false,
    };
    if signed_in { next.run(request).await } else { web::login_page() }
}
