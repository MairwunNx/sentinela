//! The event bus: every source of events (a motion detector, a camera's link, a door sensor) implements [Source]
//! and sends [Event]s into one channel. The core reads the channel and knows no source by name.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Motion,
    Person,
    Sound,
    Offline,
    Online,
    /// A door or window sensor opened. Nothing sends it yet: it waits for sensors over MQTT or a webhook.
    Contact,
}

impl EventKind {
    pub const ALL: [EventKind; 6] = [Self::Motion, Self::Person, Self::Sound, Self::Offline, Self::Online, Self::Contact];

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == text)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Motion => "motion",
            Self::Person => "person",
            Self::Sound => "sound",
            Self::Offline => "offline",
            Self::Online => "online",
            Self::Contact => "contact",
        }
    }
}

/// How much an event matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    /// Worth your attention now, such as one camera gone silent.
    High,
    /// Act at once, such as every camera and the router gone: no link or no power at home.
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

/// One event from a source.
#[derive(Debug, Clone)]
pub struct Event {
    /// The source's name, such as `motion` or `local`.
    pub source: String,
    pub camera: Option<String>,
    pub zone: Option<String>,
    pub kind: EventKind,
    /// From 0 to 1. A source that can't tell says 1.
    pub confidence: f32,
    /// Milliseconds since the Unix epoch.
    pub at: i64,
    pub severity: Severity,
    /// Words for a person, such as how long a camera was silent.
    pub detail: Option<String>,
    /// A still of what the source saw, such as a JPEG with frames around the people found, on the server's disk.
    pub picture: Option<PathBuf>,
}

pub type EventSender = mpsc::Sender<Event>;
pub type EventReceiver = mpsc::Receiver<Event>;

/// The bus. A source waits when it's full, so no event is lost to a burst.
pub fn bus() -> (EventSender, EventReceiver) {
    mpsc::channel(1024)
}

/// A source of events. Implement it, start it in `app/`, and the core takes its events: no change to the
/// state machine.
pub trait Source: Send + 'static {
    fn name(&self) -> &'static str;

    /// Sends events into `bus` until it ends or the bus closes.
    fn run(self: Box<Self>, bus: EventSender) -> Pin<Box<dyn Future<Output = ()> + Send>>;
}
