use std::sync::Arc;

use tokio::sync::watch;

use super::action::DetectPeople;

/// Looks for people where the cameras see motion while the home is guarded, until the service stops.
pub async fn run(detect_people: Arc<DetectPeople>, stop: watch::Receiver<bool>) {
    detect_people.run(stop).await;
}
