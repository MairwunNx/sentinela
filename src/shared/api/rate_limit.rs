use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::shared::lib::rate_limit::RateLimit;
use crate::shared::lib::time::now_ms;

/// The limit and the header with the visitor's address behind a trusted proxy, or none for the connection's.
#[derive(Clone)]
pub struct Limit {
    pub limit: Arc<RateLimit>,
    pub client_ip_header: Option<String>,
}

/// Answers 429 with `Retry-After` once the visitor's address, or everyone together, used up the window.
pub async fn rate_limit(State(limit): State<Limit>, ConnectInfo(peer): ConnectInfo<SocketAddr>, request: Request, next: Next) -> Response {
    let forwarded = limit.client_ip_header.as_deref().and_then(|name| request.headers().get(name)).and_then(|value| value.to_str().ok());
    let key = forwarded.and_then(|value| value.split(',').next()).map(str::trim).map_or_else(|| peer.ip().to_string(), str::to_owned);
    match limit.limit.hit(&key, now_ms()) {
        Ok(()) => next.run(request).await,
        Err(wait_ms) => {
            tracing::warn!(client = %key, "Too many sign-in attempts");
            let seconds = (wait_ms / 1000 + 1).to_string();
            (StatusCode::TOO_MANY_REQUESTS, [(header::RETRY_AFTER, seconds)], "too many attempts: wait and try again").into_response()
        }
    }
}
