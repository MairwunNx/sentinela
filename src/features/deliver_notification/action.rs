use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinSet;

use super::db;
use crate::entities::delivery::{self, Delivery, Status};
use crate::shared::infra::db::Db;
use crate::shared::infra::notify::{Notification, Notifier, NotifyError, Recipient, Severity};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// One line of the routing: a channel, a recipient on it, and the lowest severity the recipient wants.
#[derive(Clone)]
pub struct Route {
    pub channel: Arc<dyn Notifier>,
    pub recipient: Recipient,
    pub min_severity: Severity,
}

/// Sends a notification along every route that wants its severity, each recipient in their language. Every route
/// runs on its own: a failure waits 1, 2, 4, 8, then 16 seconds between attempts, or as long as the channel asks,
/// and never holds up another channel. A channel that can edit rewrites the incident's first message.
pub struct DeliverNotification {
    db: Db,
    routes: Vec<Route>,
}

/// Attempts per route, the first included.
const ATTEMPTS: u32 = 6;
const FIRST_PAUSE: Duration = Duration::from_secs(1);
/// The longest pause, even when a channel asks for more.
const LONGEST_PAUSE: Duration = Duration::from_secs(60);

impl DeliverNotification {
    pub fn new(db: Db, routes: Vec<Route>) -> Self {
        Self { db, routes }
    }

    /// How each route ended, in the order they finished.
    pub async fn run(&self, notification: Notification) -> Vec<Delivery> {
        let notification = Arc::new(notification);
        let mut running = JoinSet::new();
        for route in self.routes.iter().filter(|route| notification.severity >= route.min_severity) {
            running.spawn(deliver(self.db.clone(), route.clone(), notification.clone()));
        }
        // Without a channel that wants it, the log is the only place the notification reaches.
        if running.is_empty() {
            tracing::info!(severity = notification.severity.as_str(), title = %notification.title.en, "Notification: {}", notification.body.en);
        }
        let mut deliveries = Vec::new();
        while let Some(done) = running.join_next().await {
            match done {
                Ok(delivery) => deliveries.push(delivery),
                Err(error) => tracing::error!("A delivery stopped: {error}"),
            }
        }
        deliveries
    }
}

/// One route, with its retries, then a line in the delivery journal.
async fn deliver(db: Db, route: Route, notification: Arc<Notification>) -> Delivery {
    let channel = route.channel.name().to_owned();
    // A rewrite stays quiet: news more severe than the message shows comes as a new one, so the phone rings.
    let mut open = match (&notification.incident, route.channel.capabilities().edit) {
        (Some(incident), true) => find_open(&db, incident, &channel, &route.recipient.address)
            .await
            .filter(|(_, shown)| Severity::parse(shown).is_some_and(|shown| notification.severity <= shown))
            .map(|(id, _)| id),
        _ => None,
    };
    let mut pause = FIRST_PAUSE;
    let mut attempts = 0;
    let (status, message_id, error) = loop {
        attempts += 1;
        let result = match &open {
            Some(id) if notification.closes => {
                route.channel.close(&route.recipient, id, &notification).await.map(|()| (Status::Closed, Some(id.clone())))
            }
            Some(id) => route.channel.update(&route.recipient, id, &notification).await.map(|()| (Status::Updated, Some(id.clone()))),
            None => route.channel.send(&route.recipient, &notification).await.map(|id| (Status::Sent, id)),
        };
        match result {
            Ok((status, message_id)) => break (status, message_id, None),
            // The message to rewrite is gone or too old: a new one takes its place.
            Err(error) if error.permanent && open.is_some() => {
                tracing::warn!(channel, "Can't rewrite the message, sending a new one: {error}");
                open = None;
            }
            Err(error) if error.permanent || attempts >= ATTEMPTS => break (Status::Failed, None, Some(error)),
            Err(error) => {
                let wait = error.retry_after.unwrap_or(pause).min(LONGEST_PAUSE);
                tracing::warn!(channel, attempt = attempts, wait_s = wait.as_secs_f32(), "Delivery failed, trying again: {error}");
                tokio::time::sleep(wait).await;
                pause = (pause * 2).min(LONGEST_PAUSE);
            }
        }
    };
    let delivery = Delivery {
        at: now_ms(),
        incident: notification.incident.clone(),
        channel,
        recipient: route.recipient.address.clone(),
        severity: notification.severity.as_str(),
        status,
        message_id,
        attempts,
        error: error.as_ref().map(NotifyError::to_string),
    };
    match &error {
        None => tracing::info!(
            channel = delivery.channel,
            status = status.as_str(),
            attempts,
            severity = delivery.severity,
            language = route.recipient.language.as_str(),
            "Notification delivered"
        ),
        Some(error) => tracing::error!(channel = delivery.channel, attempts, "Notification not delivered: {error}"),
    }
    if let Err(error) = record(&db, &delivery).await {
        tracing::error!("Can't record a delivery: {error}");
    }
    delivery
}

async fn find_open(db: &Db, incident: &str, channel: &str, recipient: &str) -> Option<(String, String)> {
    let found: Result<Option<(String, String)>, AppError> = async {
        let mut tx = db.begin().await?;
        let found = db::open_message(&mut tx, incident, channel, recipient).await?;
        tx.commit().await?;
        Ok(found)
    }
    .await;
    found.unwrap_or_else(|error| {
        tracing::error!("Can't look up the incident's message: {error}");
        None
    })
}

async fn record(db: &Db, delivery: &Delivery) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    delivery::create(&mut tx, delivery).await?;
    tx.commit().await?;
    Ok(())
}
