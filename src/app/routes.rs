use axum::Router;
use axum::routing::get;

use super::container::Container;
use crate::features::health;
use crate::shared::api::web;

/// Each handler gets only its own action as state. Every other path goes to the embedded web app.
pub fn router(container: Container) -> Router {
    Router::new().route("/health", get(health::handle).with_state(container.check_health)).fallback(web::serve)
}
