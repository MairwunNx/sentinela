use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::action::SendHeartbeat;

/// Beats every `every` until the service stops, the first time right at the start.
pub async fn run(send_heartbeat: Arc<SendHeartbeat>, every: Duration, mut stop: watch::Receiver<bool>) {
    let mut interval = tokio::time::interval(every);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            _ = interval.tick() => {
                if let Err(error) = send_heartbeat.run().await {
                    tracing::warn!("The heartbeat failed: {error}");
                }
            }
            _ = stop.changed() => break,
        }
    }
}
