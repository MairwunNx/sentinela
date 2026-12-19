use std::sync::Arc;

use crate::shared::infra::heartbeat::Heartbeat;
use crate::shared::infra::metrics::Metrics;
use crate::shared::lib::errors::AppError;

/// Tells the outside dead man's switch that the service is alive. A failed beat waits for the next one.
pub struct SendHeartbeat {
    heartbeat: Heartbeat,
    metrics: Arc<Metrics>,
}

impl SendHeartbeat {
    pub fn new(heartbeat: Heartbeat, metrics: Arc<Metrics>) -> Self {
        Self { heartbeat, metrics }
    }

    pub async fn run(&self) -> Result<(), AppError> {
        let result = self.heartbeat.beat().await;
        let up = f64::from(u8::from(result.is_ok()));
        self.metrics.set_gauge("sentinela_heartbeat_up", "1 when the last heartbeat reached its service.", &[], up);
        result.map_err(AppError::Upstream)
    }
}
