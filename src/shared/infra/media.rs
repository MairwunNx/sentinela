//! Reads a camera's stream from go2rtc's RTSP server through FFmpeg: small grey frames for the motion detector, colour
//! frames for the person detector, A-law audio for the sound detector. go2rtc stays the cameras' only client (decision-4): it serves every reader
//! from the one session it holds to the camera. FFmpeg dies with its reader.

use std::process::Stdio;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::{Child, ChildStdout, Command};

use crate::shared::lib::rgb::RgbPicture;
use crate::shared::lib::url::percent_encode;

/// Bytes of 100 ms of 8 kHz A-law audio: one byte a sample.
pub const SOUND_WINDOW: usize = 800;

/// go2rtc's RTSP server, such as `rtsp://127.0.0.1:8554`.
pub struct Media {
    base: String,
}

/// Grey frames of one stream, one byte a pixel, row by row.
pub struct Frames {
    _ffmpeg: Child,
    out: ChildStdout,
    size: usize,
}

/// Colour frames of one stream, RGB, 3 bytes a pixel, row by row.
pub struct Pictures {
    _ffmpeg: Child,
    out: ChildStdout,
    width: usize,
    height: usize,
}

/// A-law audio of one stream, in windows of 100 ms.
pub struct Sound {
    _ffmpeg: Child,
    out: ChildStdout,
}

impl Media {
    pub fn new(base: &str) -> Self {
        Self { base: base.trim_end_matches('/').to_owned() }
    }

    /// The stream's picture at `fps` frames a second, scaled to `width` × `height`.
    pub fn frames(&self, stream: &str, fps: u32, width: u32, height: u32) -> Result<Frames, String> {
        let url = format!("{}/{}?video", self.base, percent_encode(stream));
        let filter = format!("fps={fps},scale={width}:{height}:flags=area,format=gray");
        let args = ["-an", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "gray", "pipe:1"];
        let (ffmpeg, out) = spawn(stream, &url, &args)?;
        Ok(Frames { _ffmpeg: ffmpeg, out, size: width as usize * height as usize })
    }

    /// The stream's picture in colour at `fps` frames a second, scaled to `width` × `height`.
    pub fn pictures(&self, stream: &str, fps: u32, width: u32, height: u32) -> Result<Pictures, String> {
        let url = format!("{}/{}?video", self.base, percent_encode(stream));
        let filter = format!("fps={fps},scale={width}:{height}:flags=bilinear");
        let args = ["-an", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "rgb24", "pipe:1"];
        let (ffmpeg, out) = spawn(stream, &url, &args)?;
        Ok(Pictures { _ffmpeg: ffmpeg, out, width: width as usize, height: height as usize })
    }

    /// The stream's sound as 8 kHz mono A-law (G.711, PCMA). A Tapo camera sends it as it is, FFmpeg converts any
    /// other codec. The URL asks for every track: a Tapo camera that go2rtc dials for the sound alone sends nothing.
    pub fn sound(&self, stream: &str) -> Result<Sound, String> {
        let url = format!("{}/{}", self.base, percent_encode(stream));
        let args = ["-vn", "-c:a", "pcm_alaw", "-ar", "8000", "-ac", "1", "-f", "alaw", "pipe:1"];
        let (ffmpeg, out) = spawn(stream, &url, &args)?;
        Ok(Sound { _ffmpeg: ffmpeg, out })
    }
}

impl Frames {
    /// The next frame, or none once the stream ends.
    pub async fn next(&mut self) -> Option<Vec<u8>> {
        let mut frame = vec![0; self.size];
        self.out.read_exact(&mut frame).await.ok()?;
        Some(frame)
    }
}

impl Pictures {
    /// The next frame, or none once the stream ends.
    pub async fn next(&mut self) -> Option<RgbPicture> {
        let mut data = vec![0; self.width * self.height * 3];
        self.out.read_exact(&mut data).await.ok()?;
        Some(RgbPicture::new(self.width, self.height, data))
    }
}

impl Sound {
    /// The next 100 ms, or none once the stream ends.
    pub async fn next(&mut self) -> Option<Vec<u8>> {
        let mut window = vec![0; SOUND_WINDOW];
        self.out.read_exact(&mut window).await.ok()?;
        Some(window)
    }
}

/// Starts FFmpeg on the URL, which carries no password: go2rtc holds the camera's. Its errors go to the log. One
/// decoding thread: a small picture needs no more, and each thread holds frames of its own in memory.
fn spawn(stream: &str, url: &str, output: &[&str]) -> Result<(Child, ChildStdout), String> {
    let mut ffmpeg = Command::new("ffmpeg")
        .args(["-hide_banner", "-nostdin", "-loglevel", "error", "-threads", "1", "-rtsp_transport", "tcp", "-i", url])
        .args(output)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("Can't start FFmpeg: {error}"))?;
    let out = ffmpeg.stdout.take().expect("stdout is piped");
    if let Some(errors) = ffmpeg.stderr.take() {
        let stream = stream.to_owned();
        tokio::spawn(async move {
            let mut lines = BufReader::new(errors).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                tracing::warn!(stream, "FFmpeg: {line}");
            }
        });
    }
    Ok((ffmpeg, out))
}
