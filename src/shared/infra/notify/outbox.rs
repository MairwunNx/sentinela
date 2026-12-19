use tokio::sync::mpsc;

use super::model::Notification;

/// The port the features notify through: it queues the notification and returns at once. The delivery, with its
/// routes and retries, runs apart, so a slow channel never holds up the guard.
#[derive(Clone)]
pub struct Outbox(mpsc::UnboundedSender<Notification>);

pub type OutboxReceiver = mpsc::UnboundedReceiver<Notification>;

pub fn outbox() -> (Outbox, OutboxReceiver) {
    let (sender, receiver) = mpsc::unbounded_channel();
    (Outbox(sender), receiver)
}

impl Outbox {
    pub fn post(&self, notification: Notification) {
        if self.0.send(notification).is_err() {
            tracing::warn!("The delivery stopped: a notification is lost");
        }
    }
}
