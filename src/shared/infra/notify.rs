//! The port that tells people what happens. The Telegram bot and other channels plug in here (TASK-10, TASK-27);
//! until then [LogNotifier] writes each message to the log.

/// A message for the people the service serves.
#[derive(Debug, Clone)]
pub struct Notification {
    pub text: String,
    /// An alarm: a channel that can should break through silence.
    pub urgent: bool,
}

pub trait Notifier: Send + Sync {
    fn send(&self, notification: Notification);
}

pub struct LogNotifier;

impl Notifier for LogNotifier {
    fn send(&self, notification: Notification) {
        tracing::info!(urgent = notification.urgent, "Notification: {}", notification.text);
    }
}
