//! The port that pulls the cameras' streams while the home is guarded. TASK-8 brings the driver; until then
//! [NoStreams] only says in the log what it would do.

/// Starts and stops pulling every enabled camera's streams.
pub trait StreamControl: Send + Sync {
    fn start(&self);
    /// Stops pulling. `for_restart` closes the current segments cleanly before the process exits.
    fn stop(&self, for_restart: bool);
}

pub struct NoStreams;

impl StreamControl for NoStreams {
    fn start(&self) {
        tracing::info!("Streams start: no stream driver yet, so nothing is pulled");
    }

    fn stop(&self, for_restart: bool) {
        tracing::info!(for_restart, "Streams stop: no stream driver yet, so nothing to close");
    }
}
