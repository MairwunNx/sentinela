use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::action::FollowIncidents;

/// Follows the incidents every second until the service stops.
pub async fn run(follow_incidents: Arc<FollowIncidents>, mut stop: watch::Receiver<bool>) {
    let mut interval = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            _ = interval.tick() => {
                if let Err(error) = follow_incidents.run().await {
                    tracing::error!("Can't follow the incidents: {error}");
                }
            }
            _ = stop.changed() => break,
        }
    }
}
