use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::JoinSet;

use super::db;
use crate::entities::arming::{self, Mode};
use crate::entities::delivery::{self, Delivery, Status};
use crate::entities::{alarm_ack, audit, chat_user, user_language};
use crate::shared::infra::db::Db;
use crate::shared::infra::notify::{ActionKind, Language, Notification, Notifier, NotifyError, Recipient, Severity, Text};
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
    /// The alarms that repeat now, by when they began, each with its latest message: one repeat per alarm, however
    /// often its message grows.
    repeating: Mutex<HashMap<i64, Notification>>,
}

/// Attempts per route, the first included.
const ATTEMPTS: u32 = 6;
const FIRST_PAUSE: Duration = Duration::from_secs(1);
/// The longest pause, even when a channel asks for more.
const LONGEST_PAUSE: Duration = Duration::from_secs(60);
/// A critical alert with “I've got it” comes again this often until someone presses it, at most [REPEATS] times.
const REPEAT_EVERY: Duration = Duration::from_secs(30);
const REPEATS: u32 = 10;

impl DeliverNotification {
    pub fn new(db: Db, routes: Vec<Route>) -> Self {
        Self { db, routes, repeating: Mutex::default() }
    }

    /// How each route ended, in the order they finished. A critical alarm with “I've got it” then comes again
    /// every 30 seconds, as a new message on each channel that doesn't repeat by itself, until someone
    /// acknowledges it, the alarm ends, or 10 repeats went out.
    pub async fn run(&self, notification: Notification) -> Vec<Delivery> {
        let deliveries = self.deliver_all(&notification).await;
        let alarm = notification.incident.as_deref().and_then(arming::incident_since);
        let acknowledgeable = notification.actions.iter().any(|action| action.kind == ActionKind::Ack);
        let (Some(since), true, Severity::Critical, false, 0) =
            (alarm, acknowledgeable, notification.severity, notification.closes, notification.repeat)
        else {
            return deliveries;
        };
        {
            let mut repeating = self.repeating.lock().expect("the repeats' lock holds");
            // The alarm repeats already: the next repeat takes this newer message.
            if let Some(latest) = repeating.get_mut(&since) {
                *latest = notification;
                return deliveries;
            }
            repeating.insert(since, notification);
        }
        self.repeat(since).await;
        self.repeating.lock().expect("the repeats' lock holds").remove(&since);
        deliveries
    }

    async fn repeat(&self, since: i64) {
        for repeat in 1..=REPEATS {
            tokio::time::sleep(REPEAT_EVERY).await;
            match self.still_unacknowledged(since).await {
                Ok(true) => {}
                Ok(false) => break,
                Err(error) => {
                    tracing::error!("Can't check the alarm's acknowledgement: {error}");
                    break;
                }
            }
            let Some(notification) = self.repeating.lock().expect("the repeats' lock holds").get(&since).cloned() else { break };
            let mut again = notification.clone();
            again.repeat = repeat;
            again.title = Text::new(
                format!("{} ({repeat}/{REPEATS})", notification.title.en),
                format!("{} ({repeat}/{REPEATS})", notification.title.es),
                format!("{} ({repeat}/{REPEATS})", notification.title.ru),
            );
            // Each repeat says why it comes and how to stop it, and the last one says it is the last.
            let (en, es, ru) = if repeat == REPEATS {
                (
                    "The last reminder: the alarm goes on until someone disarms.",
                    "Último aviso: la alarma sigue hasta que alguien desactive la vigilancia.",
                    "Последнее напоминание: тревога идёт, пока охрану не снимут.",
                )
            } else {
                (
                    "Nobody took it yet: “👌 Got it” stops the reminders.",
                    "Nadie la ha recibido: “👌 Recibido” para los avisos.",
                    "Тревогу ещё никто не принял: «👌 Принял» остановит напоминания.",
                )
            };
            again.body = Text::new(
                format!("{}\n\n{en}", notification.body.en),
                format!("{}\n\n{es}", notification.body.es),
                format!("{}\n\n{ru}", notification.body.ru),
            );
            // The picture went with the first message, and the arrows stay under it: they turn what it shows.
            again.media.clear();
            again.actions.retain(|action| action.kind != ActionKind::Turn);
            tracing::warn!(repeat, "Nobody acknowledged the alarm: once more");
            self.deliver_all(&again).await;
        }
    }

    /// True while the alarm that began at `since` goes on and nobody pressed “I've got it”.
    async fn still_unacknowledged(&self, since: i64) -> Result<bool, AppError> {
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        let started = audit::intrusion_start(&mut tx).await?;
        let acknowledged = alarm_ack::read(&mut tx, since).await?;
        tx.commit().await?;
        Ok(state.mode == Mode::Alarm && started == Some(since) && acknowledged.is_none())
    }

    async fn deliver_all(&self, notification: &Notification) -> Vec<Delivery> {
        let notification = Arc::new(notification.clone());
        let mut running = JoinSet::new();
        for route in self.routes.iter().filter(|route| notification.severity >= route.min_severity) {
            if notification.repeat > 0 && route.channel.capabilities().critical_repeat {
                continue;
            }
            let Some(route) = self.resolve(route).await else { continue };
            if notification.to.as_ref().is_some_and(|to| *to != route.recipient.address) {
                continue;
            }
            running.spawn(deliver(self.db.clone(), route, notification.clone()));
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

impl DeliverNotification {
    /// The route with the recipient as the channel knows them now: the ID behind a `@username` and the language they
    /// chose. None for a username nobody bound yet: they never wrote to the bot, so it can't write to them.
    async fn resolve(&self, route: &Route) -> Option<Route> {
        let channel = route.channel.name().to_owned();
        let address = route.recipient.address.clone();
        let found: Result<(Option<chat_user::ChatUser>, Option<Language>), AppError> = async {
            let mut tx = self.db.begin().await?;
            let found = match address.strip_prefix('@') {
                Some(username) => chat_user::read_listed(&mut tx, &channel, username).await?,
                None => chat_user::read(&mut tx, &channel, &address).await?,
            };
            // The language the person chose in the bot or the web app: one choice per Telegram ID.
            let id = found.as_ref().map_or(address.as_str(), |user| user.user_id.as_str()).parse::<i64>().ok();
            let language = match id {
                Some(id) => user_language::read(&mut tx, id).await?,
                None => None,
            };
            tx.commit().await?;
            Ok((found, language))
        }
        .await;
        let (found, language) = match found {
            Ok(found) => found,
            Err(error) => {
                tracing::error!("Can't look up the recipient: {error}");
                (None, None)
            }
        };
        let mut route = route.clone();
        if let Some(language) = language {
            route.recipient.language = language;
        }
        match found {
            Some(user) => {
                route.recipient.address = user.user_id;
            }
            None if address.starts_with('@') => {
                tracing::warn!(
                    channel,
                    recipient = address,
                    "Can't receive notifications: never pressed /start, so the bot doesn't know the ID"
                );
                return None;
            }
            None => {}
        }
        Some(route)
    }
}

/// One route, with its retries, then a line in the delivery journal.
async fn deliver(db: Db, route: Route, notification: Arc<Notification>) -> Delivery {
    let channel = route.channel.name().to_owned();
    // A rewrite stays quiet: news more severe than the message shows comes as a new one, so the phone rings.
    let mut open = match (&notification.incident, route.channel.capabilities().edit && notification.repeat == 0) {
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
