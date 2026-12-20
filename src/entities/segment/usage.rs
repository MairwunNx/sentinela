use std::sync::Mutex;

/// What the recordings take, as the last pass of the storage saw it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usage {
    /// Bytes of segments in the bucket.
    pub stored_bytes: i64,
    /// Bytes of segments waiting on the server's disk for the upload.
    pub queued_bytes: i64,
    /// Whether the bucket took the last uploads. None without a bucket.
    pub bucket_up: Option<bool>,
    /// When the pass ended, in milliseconds since the Unix epoch.
    pub at: i64,
}

/// The usage in memory, shared by the storage that writes it after each pass and whoever reads it: the sums would
/// cost a scan of every segment otherwise.
#[derive(Default)]
pub struct UsageBoard {
    state: Mutex<Option<Usage>>,
}

impl UsageBoard {
    /// None before the first pass.
    pub fn read(&self) -> Option<Usage> {
        *self.lock()
    }

    pub fn write(&self, usage: Usage) {
        *self.lock() = Some(usage);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Usage>> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
