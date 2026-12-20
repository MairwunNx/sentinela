use std::sync::Arc;

use tokio::sync::watch;

use super::action::DetectSound;

/// Listens to the cameras while the home is guarded, until the service stops.
pub async fn run(detect_sound: Arc<DetectSound>, stop: watch::Receiver<bool>) {
    detect_sound.run(stop).await;
}
