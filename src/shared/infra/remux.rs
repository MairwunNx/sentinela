//! FFmpeg, for what Sentinela hands out as a file: a clip of the recordings as an ordinary MP4. It only copies
//! the streams into a new container, never encodes.

use std::path::Path;
use std::time::Duration;

use tokio::process::Command;

/// How long one remux may take: a clip of 50 MB takes well under a second.
const REMUX_TIMEOUT: Duration = Duration::from_secs(60);

pub struct Remux {
    ffmpeg: String,
}

impl Remux {
    /// `ffmpeg` is the program to run, `ffmpeg` from the PATH in the image.
    pub fn new(ffmpeg: &str) -> Self {
        Self { ffmpeg: ffmpeg.to_owned() }
    }

    /// Copies fragmented MP4 from `input` into a plain MP4 at `output`, with the index in front, so a player
    /// starts before the whole file arrives. Timestamps start at zero.
    pub async fn faststart(&self, input: &Path, output: &Path) -> Result<(), String> {
        let run = Command::new(&self.ffmpeg)
            .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
            .arg(input)
            .args(["-map", "0", "-c", "copy", "-avoid_negative_ts", "make_zero", "-movflags", "+faststart", "-f", "mp4"])
            .arg(output)
            .kill_on_drop(true)
            .output();
        let done = tokio::time::timeout(REMUX_TIMEOUT, run)
            .await
            .map_err(|_| format!("FFmpeg took longer than {} s", REMUX_TIMEOUT.as_secs()))?
            .map_err(|error| format!("can't run {}: {error}", self.ffmpeg))?;
        if !done.status.success() {
            let said = String::from_utf8_lossy(&done.stderr);
            return Err(format!("FFmpeg failed ({}): {}", done.status, said.trim()));
        }
        Ok(())
    }
}
