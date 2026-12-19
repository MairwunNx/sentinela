use std::sync::Arc;

use axum::extract::State;
use axum::http::header;
use axum::response::IntoResponse;

use super::action::ServeMetrics;

/// `GET /metrics` on the metrics port.
pub async fn handle(State(serve_metrics): State<Arc<ServeMetrics>>) -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")], serve_metrics.run())
}
