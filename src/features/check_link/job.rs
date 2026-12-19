use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::action::CheckLink;

/// Checks the link every `every` until the service stops, the first time right at the start.
pub async fn run(check_link: Arc<CheckLink>, every: Duration, mut stop: watch::Receiver<bool>) {
    let mut interval = tokio::time::interval(every);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            _ = interval.tick() => {
                if let Err(error) = check_link.run().await {
                    tracing::error!("Can't check the link: {error}");
                }
            }
            _ = stop.changed() => break,
        }
    }
}
