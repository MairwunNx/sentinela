//! Events sent to the service by hand, through `POST /local/events` on the machine itself. For a check before you
//! leave, and the reference for a new source: a source is only this, a [Source] that sends [Event]s.

use std::future::Future;
use std::pin::Pin;

use tokio::sync::mpsc;

use crate::shared::infra::events::{Event, EventSender, Source};

/// The source's end: takes what the inbox gets.
pub struct LocalSource {
    inbox: mpsc::Receiver<Event>,
}

/// Where events by hand go in.
#[derive(Clone)]
pub struct LocalInbox(mpsc::Sender<Event>);

pub fn local() -> (LocalSource, LocalInbox) {
    let (sender, inbox) = mpsc::channel(64);
    (LocalSource { inbox }, LocalInbox(sender))
}

impl LocalInbox {
    /// False when the source has stopped.
    pub async fn send(&self, event: Event) -> bool {
        self.0.send(event).await.is_ok()
    }
}

impl Source for LocalSource {
    fn name(&self) -> &'static str {
        "local"
    }

    fn run(mut self: Box<Self>, bus: EventSender) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        Box::pin(async move {
            while let Some(event) = self.inbox.recv().await {
                if bus.send(event).await.is_err() {
                    break;
                }
            }
        })
    }
}
