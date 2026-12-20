use std::sync::Arc;

use tokio::sync::watch;

use super::action::DetectMotion;

/// Watches the cameras for motion while the home is guarded, until the service stops.
pub async fn run(detect_motion: Arc<DetectMotion>, stop: watch::Receiver<bool>) {
    detect_motion.run(stop).await;
}
