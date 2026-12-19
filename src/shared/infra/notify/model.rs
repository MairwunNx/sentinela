use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::time::Duration;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How much a notification matters. Each recipient sets the lowest it wants.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The guard turned on, a pause ended: worth knowing, never urgent.
    #[default]
    Info,
    /// Someone came in through an entry zone, a camera went quiet.
    Warning,
    /// The alarm.
    Critical,
}

impl Severity {
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Info, Self::Warning, Self::Critical].into_iter().find(|severity| severity.as_str() == text)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }
}

/// The languages the service speaks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// English.
    #[default]
    En,
    /// Spanish.
    Es,
    /// Russian.
    Ru,
}

impl Language {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Ru => "ru",
        }
    }
}

/// One text in every language the service speaks: each recipient reads it in their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub en: String,
    pub es: String,
    pub ru: String,
}

impl Text {
    pub fn new(en: impl Into<String>, es: impl Into<String>, ru: impl Into<String>) -> Self {
        Self { en: en.into(), es: es.into(), ru: ru.into() }
    }

    pub fn get(&self, language: Language) -> &str {
        match language {
            Language::En => &self.en,
            Language::Es => &self.es,
            Language::Ru => &self.ru,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(dead_code, reason = "snapshots (TASK-8) and clips (TASK-9) bring media")]
pub enum MediaKind {
    Photo,
    Video,
}

/// A snapshot or a clip on the server's disk.
#[derive(Debug, Clone)]
pub struct Media {
    pub kind: MediaKind,
    pub path: PathBuf,
    pub bytes: u64,
    /// Where the web app shows it, for a channel that can't carry the file.
    pub link: Option<String>,
}

/// What a button under a notification does. Every two-way channel and the web app run the same features for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Disarm,
    Mute,
    #[expect(dead_code, reason = "the bot (TASK-10) sends snapshots")]
    Snapshots,
    #[expect(dead_code, reason = "the critical repeat (TASK-10) waits for it")]
    Ack,
}

impl ActionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disarm => "disarm",
            Self::Mute => "mute",
            Self::Snapshots => "snapshots",
            Self::Ack => "ack",
        }
    }
}

/// A button: its label in every language and the signed token that a press or a link brings back.
#[derive(Debug, Clone)]
pub struct Action {
    pub kind: ActionKind,
    pub label: Text,
    pub token: String,
}

/// A message for the people the service serves, the same for every channel.
#[derive(Debug, Clone)]
pub struct Notification {
    pub severity: Severity,
    pub title: Text,
    pub body: Text,
    pub media: Vec<Media>,
    pub actions: Vec<Action>,
    /// Notifications with the same key belong together: a channel that can edit updates its first message.
    pub incident: Option<String>,
    /// The incident is over: the channel closes its message, buttons gone, instead of sending a new one.
    pub closes: bool,
    /// Milliseconds since the Unix epoch.
    pub at: i64,
}

impl Notification {
    pub fn new(severity: Severity, title: Text, body: Text, at: i64) -> Self {
        Self { severity, title, body, media: Vec::new(), actions: Vec::new(), incident: None, closes: false, at }
    }
}

/// What a channel can do. The delivery adapts: a channel without buttons gets links to the web app, one without
/// video a snapshot and a link to the clip, one that can't edit a new message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub photo: bool,
    pub video: bool,
    /// The largest file it takes, in bytes.
    pub max_upload_bytes: u64,
    pub buttons: bool,
    /// It edits a message it sent.
    pub edit: bool,
    /// It repeats a critical notification until someone acknowledges it.
    pub critical_repeat: bool,
    /// Commands and presses come back from it.
    pub two_way: bool,
}

/// One person or endpoint on a channel: a Telegram chat's ID, a webhook's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipient {
    pub address: String,
    pub language: Language,
}

/// Why a channel didn't take a message.
#[derive(Debug, Clone)]
pub struct NotifyError {
    /// Never a token or a password.
    pub message: String,
    /// Trying again won't help: a wrong chat, a blocked bot, a 4xx answer.
    pub permanent: bool,
    /// The channel asked to wait this long.
    pub retry_after: Option<Duration>,
}

impl NotifyError {
    pub fn temporary(message: impl Into<String>) -> Self {
        Self { message: message.into(), permanent: false, retry_after: None }
    }

    pub fn permanent(message: impl Into<String>) -> Self {
        Self { message: message.into(), permanent: true, retry_after: None }
    }
}

impl std::fmt::Display for NotifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

pub type Sending<'a, T> = Pin<Box<dyn Future<Output = Result<T, NotifyError>> + Send + 'a>>;

/// A channel. Implement it in `shared/infra/notify/<channel>/`, add its line to the config and to `app/`, and every
/// feature reaches it.
pub trait Notifier: Send + Sync {
    /// `telegram`, `webhook:<name>`: the delivery journal keeps it.
    fn name(&self) -> &str;

    fn capabilities(&self) -> Capabilities;

    /// Sends a new message: the channel's ID of it, if the channel has one.
    fn send<'a>(&'a self, to: &'a Recipient, notification: &'a Notification) -> Sending<'a, Option<String>>;

    /// Rewrites a message it sent with newer news of the same incident.
    fn update<'a>(&'a self, to: &'a Recipient, message_id: &'a str, notification: &'a Notification) -> Sending<'a, ()> {
        let _ = (to, message_id, notification);
        Box::pin(async { Err(NotifyError::permanent(format!("{} can't edit a message", self.name()))) })
    }

    /// Rewrites a message it sent for the last time and takes its buttons away.
    fn close<'a>(&'a self, to: &'a Recipient, message_id: &'a str, notification: &'a Notification) -> Sending<'a, ()> {
        self.update(to, message_id, notification)
    }
}
