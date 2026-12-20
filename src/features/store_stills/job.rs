use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::action::StoreStills;

/// How often the stills go up: the bot and the web app show them from the bucket within seconds.
const EVERY: Duration = Duration::from_secs(5);

/// Stores the incidents' stills every few seconds until the service stops. What waits at the stop goes up after the
/// next start.
pub async fn run(store_stills: Arc<StoreStills>, mut stop: watch::Receiver<bool>) {
    let mut interval = tokio::time::interval(EVERY);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            _ = interval.tick() => match store_stills.run().await {
                Ok(stored) => {
                    if stored.uploaded + stored.expired > 0 {
                        tracing::info!(uploaded = stored.uploaded, expired = stored.expired, "Stills stored");
                    }
                }
                Err(error) => tracing::error!("Can't store the stills: {error}"),
            },
            _ = stop.changed() => break,
        }
    }
}
