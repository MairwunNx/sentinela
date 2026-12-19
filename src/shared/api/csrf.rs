//! Defences of the API against other sites: a request that a page of another origin started is refused, and a
//! change needs `X-CSRF-Token`, which only a page that read `/api/me` knows.

use axum::extract::Request;
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::cookies;
use crate::shared::lib::crypto::{csrf_token, same};

/// Refuses a request whose `Origin` names another host, and a script's request that the browser marks as
/// cross-site. A link from another site, such as Telegram's callback, still opens.
pub async fn same_origin(request: Request, next: Next) -> Response {
    if from_another_site(request.headers()) {
        return (StatusCode::FORBIDDEN, "another site's request").into_response();
    }
    next.run(request).await
}

/// A change (POST, PUT, PATCH, DELETE) of a signed-in visitor must carry `X-CSRF-Token` of the session.
pub async fn require_token(request: Request, next: Next) -> Response {
    let safe = matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if !safe && let Some(session) = cookies::read(request.headers(), cookies::SESSION) {
        let sent = request.headers().get("x-csrf-token").and_then(|value| value.to_str().ok()).unwrap_or_default();
        if !same(sent.as_bytes(), csrf_token(&session).as_bytes()) {
            return (StatusCode::FORBIDDEN, "missing or wrong X-CSRF-Token").into_response();
        }
    }
    next.run(request).await
}

fn from_another_site(headers: &HeaderMap) -> bool {
    let text = |name| headers.get(name).and_then(|value: &axum::http::HeaderValue| value.to_str().ok());
    if text("sec-fetch-site") == Some("cross-site") && text("sec-fetch-mode") != Some("navigate") {
        return true;
    }
    match (text(header::ORIGIN.as_str()), text(header::HOST.as_str())) {
        (Some("null"), _) => true,
        (Some(origin), Some(host)) => origin.split_once("://").map(|(_, rest)| rest) != Some(host),
        (Some(_), None) => true,
        (None, _) => false,
    }
}
