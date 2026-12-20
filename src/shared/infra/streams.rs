//! The port that pulls the cameras' streams while the home is guarded, and its go2rtc driver.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::{Mutex, watch};

use super::go2rtc::Go2rtc;
pub use super::go2rtc::Traffic;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Starts and stops pulling every enabled camera's streams.
pub trait StreamControl: Send + Sync {
    /// Opens the streams now, without waiting for them.
    fn start(&self);
    /// Stops pulling. `for_restart` leaves the streams open, so a restart of the service loses no frame.
    fn stop(&self, for_restart: bool);
    /// Brings the streams in line with the last start or stop, which also opens them again after go2rtc restarted,
    /// and tells how many packets each stream has received.
    fn sync(&self) -> BoxFuture<'_, Result<Vec<Traffic>, String>>;
    /// True from a start to the next stop that isn't for a restart: while the home is guarded.
    fn guarded(&self) -> watch::Receiver<bool>;
}

/// Without go2rtc: nothing to open, and no packets to count.
pub struct NoStreams {
    guarded: watch::Sender<bool>,
}

impl NoStreams {
    pub fn new() -> Self {
        Self { guarded: watch::Sender::new(false) }
    }
}

impl StreamControl for NoStreams {
    fn start(&self) {
        tracing::info!("Streams start: no go2rtc.url, so nothing is pulled");
    }

    fn stop(&self, _for_restart: bool) {}

    fn sync(&self) -> BoxFuture<'_, Result<Vec<Traffic>, String>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn guarded(&self) -> watch::Receiver<bool> {
        self.guarded.subscribe()
    }
}

/// The streams kept open through go2rtc's preloads.
pub struct Go2rtcStreams {
    inner: Arc<Inner>,
}

struct Inner {
    go2rtc: Go2rtc,
    /// go2rtc's names of the streams to pull: each camera's main stream and substream.
    streams: Vec<String>,
    wanted: watch::Sender<bool>,
    /// One sync at a time, so a start and a stop never interleave their calls.
    turn: Mutex<()>,
}

impl Go2rtcStreams {
    pub fn new(go2rtc: Go2rtc, streams: Vec<String>) -> Self {
        Self { inner: Arc::new(Inner { go2rtc, streams, wanted: watch::Sender::new(false), turn: Mutex::new(()) }) }
    }

    fn sync_soon(&self) {
        let inner = self.inner.clone();
        tokio::spawn(async move {
            if let Err(error) = inner.sync().await {
                tracing::warn!("Can't sync the streams yet, the next check tries again: {error}");
            }
        });
    }
}

impl StreamControl for Go2rtcStreams {
    fn start(&self) {
        self.inner.wanted.send_replace(true);
        tracing::info!(streams = self.inner.streams.join(", "), "Streams start");
        self.sync_soon();
    }

    fn stop(&self, for_restart: bool) {
        if for_restart {
            tracing::info!("Streams stay open over the restart");
            return;
        }
        self.inner.wanted.send_replace(false);
        tracing::info!("Streams stop");
        self.sync_soon();
    }

    fn sync(&self) -> BoxFuture<'_, Result<Vec<Traffic>, String>> {
        Box::pin(self.inner.sync())
    }

    fn guarded(&self) -> watch::Receiver<bool> {
        self.inner.wanted.subscribe()
    }
}

impl Inner {
    async fn sync(&self) -> Result<Vec<Traffic>, String> {
        let _turn = self.turn.lock().await;
        let open = self.go2rtc.preloads().await?;
        let wanted = *self.wanted.borrow();
        let mut failed = Vec::new();
        for stream in &self.streams {
            let is_open = open.contains(stream);
            let result = match (wanted, is_open) {
                (true, false) => self.go2rtc.preload(stream).await,
                (false, true) => self.go2rtc.unpreload(stream).await,
                _ => Ok(()),
            };
            if let Err(error) = result {
                failed.push(error);
            }
        }
        if !failed.is_empty() {
            return Err(failed.join("; "));
        }
        let traffic = self.go2rtc.traffic().await?;
        Ok(traffic.into_iter().filter(|traffic| self.streams.contains(&traffic.stream)).collect())
    }
}
