use std::sync::Arc;

use super::action::DeliverNotification;
use crate::shared::infra::notify::OutboxReceiver;

/// Takes each notification from the outbox and delivers it apart, so one that retries never holds up the next.
pub async fn run(deliver_notification: Arc<DeliverNotification>, mut outbox: OutboxReceiver) {
    while let Some(notification) = outbox.recv().await {
        let deliver_notification = deliver_notification.clone();
        tokio::spawn(async move {
            deliver_notification.run(notification).await;
        });
    }
}
