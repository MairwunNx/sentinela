//! Keeps the stills that come with events on the server's disk, where a notification channel picks them up, for a
//! week.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// How long a still stays.
const KEEP: Duration = Duration::from_secs(7 * 86_400);

pub struct Snapshots {
    dir: PathBuf,
}

impl Snapshots {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Writes a JPEG as `<camera>-<at>.jpg` and drops the stills older than a week: its path.
    pub async fn save(&self, camera: &str, at: i64, jpeg: &[u8]) -> Result<PathBuf, String> {
        tokio::fs::create_dir_all(&self.dir).await.map_err(|error| format!("Can't create {}: {error}", self.dir.display()))?;
        let name: String = camera.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
        let path = self.dir.join(format!("{name}-{at}.jpg"));
        tokio::fs::write(&path, jpeg).await.map_err(|error| format!("Can't write {}: {error}", path.display()))?;
        prune(&self.dir).await;
        Ok(path)
    }
}

async fn prune(dir: &Path) {
    let Ok(mut entries) = tokio::fs::read_dir(dir).await else { return };
    let now = SystemTime::now();
    while let Ok(Some(entry)) = entries.next_entry().await {
        let old = entry
            .metadata()
            .await
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|modified| now.duration_since(modified).ok())
            .is_some_and(|age| age > KEEP);
        if old {
            let _ = tokio::fs::remove_file(entry.path()).await;
        }
    }
}
