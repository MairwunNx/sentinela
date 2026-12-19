use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router, middleware};
use serde::Serialize;

use crate::features::{arm, disarm, health, pause_alerts, report_event, serve_metrics, set_alarm_triggers, show_alarm_triggers, show_mode};
use crate::shared::api::{local_only::local_only, web};
use crate::shared::lib::errors::AppError;

use super::container::Container;

/// The public port. Each handler gets only its own action as state. `/local/…` answers only the machine itself,
/// until the bot and the web app take these commands with a sign-in. Every other path goes to the web app.
pub fn router(container: &Container) -> Router {
    let local = Router::new()
        .route("/local/mode", get(show_mode::handle).with_state(container.show_mode.clone()))
        .route("/local/arm", post(arm::handle).with_state(container.arm.clone()))
        .route("/local/disarm", post(disarm::handle).with_state(container.disarm.clone()))
        .route("/local/pause", post(pause_alerts::handle).with_state(container.pause_alerts.clone()))
        .route("/local/events", post(report_event::handle).with_state(container.report_event.clone()))
        .route(
            "/local/triggers",
            get(show_alarm_triggers::handle)
                .with_state(container.show_alarm_triggers.clone())
                .merge(put(set_alarm_triggers::handle).with_state(container.set_alarm_triggers.clone())),
        )
        .layer(middleware::from_fn(local_only));
    Router::new().route("/health", get(health::handle).with_state(container.check_health.clone())).merge(local).fallback(web::serve)
}

/// The metrics port: Prometheus reads it, no proxy publishes it, because the metrics show the guard's mode.
pub fn metrics_router(serve_metrics: Arc<serve_metrics::ServeMetrics>) -> Router {
    Router::new().route("/metrics", get(serve_metrics::handle).with_state(serve_metrics))
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

/// The one place where the shared errors become HTTP codes.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::InvalidInput(_) => StatusCode::BAD_REQUEST,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::Db(error) => {
                tracing::error!("The database failed: {error}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
            AppError::Upstream(error) => {
                tracing::error!("{error}");
                StatusCode::BAD_GATEWAY
            }
        };
        let error = if status.is_server_error() { "internal error".to_owned() } else { self.to_string() };
        (status, Json(ErrorBody { error })).into_response()
    }
}
