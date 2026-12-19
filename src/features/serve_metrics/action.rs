use std::sync::Arc;

use crate::shared::infra::metrics::Metrics;

/// The metrics in Prometheus' text format.
pub struct ServeMetrics {
    metrics: Arc<Metrics>,
}

impl ServeMetrics {
    pub fn new(metrics: Arc<Metrics>) -> Self {
        Self { metrics }
    }

    pub fn run(&self) -> String {
        self.metrics.render()
    }
}
