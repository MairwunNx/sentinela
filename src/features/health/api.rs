use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use super::action::CheckHealth;

#[derive(Serialize)]
pub struct HealthBody {
    status: &'static str,
    version: &'static str,
}

pub async fn handle(State(check_health): State<Arc<CheckHealth>>) -> Json<HealthBody> {
    let health = check_health.run();
    Json(HealthBody { status: health.status, version: health.version })
}
