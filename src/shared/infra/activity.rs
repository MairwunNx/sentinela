//! Tells the detectors that wait for motion where something moves, so the person detector runs only then.
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct Activity(broadcast::Sender<String>);

impl Activity {
    pub fn new() -> Self {
        Self(broadcast::channel(64).0)
    }

    /// Something moves in the camera's picture now.
    pub fn moved(&self, camera: &str) {
        let _ = self.0.send(camera.to_owned());
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.0.subscribe()
    }
}

impl Default for Activity {
    fn default() -> Self {
        Self::new()
    }
}
