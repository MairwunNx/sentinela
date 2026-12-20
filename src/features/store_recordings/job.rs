use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::action::StoreRecordings;

/// How often the queue goes up and the limits are checked: a segment waits a few seconds at most.
const EVERY: Duration = Duration::from_secs(3);

/// Stores the recordings every few seconds until the service stops. The last upload at the stop is `app`'s: it
/// knows how much time the stop has left.
pub async fn run(store_recordings: Arc<StoreRecordings>, mut stop: watch::Receiver<bool>) {
    let mut interval = tokio::time::interval(EVERY);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            _ = interval.tick() => match store_recordings.run(None).await {
                Ok(stored) => {
                    if stored.dropped + stored.expired + stored.evicted > 0 {
                        tracing::info!(
                            uploaded = stored.uploaded,
                            dropped = stored.dropped,
                            expired = stored.expired,
                            evicted = stored.evicted,
                            "Recordings stored"
                        );
                    }
                }
                Err(error) => tracing::error!("Can't store the recordings: {error}"),
            },
            _ = stop.changed() => break,
        }
    }
}
