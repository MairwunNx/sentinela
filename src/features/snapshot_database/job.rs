use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use super::action::SnapshotDatabase;

/// Looks now and then whether a snapshot is due, the first time up to a minute after the start. A restart never
/// takes an extra snapshot: the action looks at the newest one in the bucket.
pub async fn run(snapshot_database: Arc<SnapshotDatabase>, mut stop: watch::Receiver<bool>) {
    let every = snapshot_database.check_every();
    let mut interval = tokio::time::interval_at(tokio::time::Instant::now() + every.min(Duration::from_secs(60)), every);
    loop {
        tokio::select! {
            _ = interval.tick() => match snapshot_database.run().await {
                Ok(Some(snapshot)) => {
                    tracing::info!(key = snapshot.key, bytes = snapshot.bytes, dropped = snapshot.dropped, "Database snapshot uploaded");
                }
                Ok(None) => {}
                Err(error) => tracing::error!("Can't snapshot the database: {error}"),
            },
            _ = stop.changed() => break,
        }
    }
}
