//! Tells the detectors that a camera's view changed, so they drop their background.
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct SceneChanges(broadcast::Sender<String>);

impl SceneChanges {
    pub fn new() -> Self {
        Self(broadcast::channel(16).0)
    }

    /// The camera turned or its view changed in another way.
    pub fn changed(&self, camera: &str) {
        let _ = self.0.send(camera.to_owned());
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.0.subscribe()
    }
}

impl Default for SceneChanges {
    fn default() -> Self {
        Self::new()
    }
}
