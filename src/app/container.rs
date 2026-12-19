use std::sync::Arc;

use crate::features::health::CheckHealth;

/// The composition root: wires the layers bottom up, shared, entities, features.
pub struct Container {
    pub check_health: Arc<CheckHealth>,
}

impl Container {
    pub fn new() -> Self {
        Self { check_health: Arc::new(CheckHealth::new(env!("CARGO_PKG_VERSION"))) }
    }
}
