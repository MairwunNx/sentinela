use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::action::AdvanceMode;

/// Ticks four times a second until the service stops, so a delay ends at most a quarter second late.
pub async fn run(advance_mode: Arc<AdvanceMode>, mut stop: watch::Receiver<bool>) {
    let mut interval = tokio::time::interval(Duration::from_millis(250));
    loop {
        tokio::select! {
            _ = interval.tick() => {
                if let Err(error) = advance_mode.run().await {
                    tracing::error!("Can't advance the guard's mode: {error}");
                }
            }
            _ = stop.changed() => break,
        }
    }
}
