use std::sync::Arc;

use super::action::HandleEvent;
use crate::shared::infra::events::EventReceiver;

/// Reads the bus until every source is gone or the service stops.
pub async fn run(handle_event: Arc<HandleEvent>, mut bus: EventReceiver) {
    while let Some(event) = bus.recv().await {
        if let Err(error) = handle_event.run(event).await {
            tracing::error!("Can't handle an event: {error}");
        }
    }
}
