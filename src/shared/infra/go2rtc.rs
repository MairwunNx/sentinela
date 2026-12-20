//! go2rtc's API, the one client of the cameras (decision-4). Sentinela keeps a stream pulled with a preload,
//! go2rtc's own consumer that holds the camera open, reads how many packets each stream has received, and takes a
//! still frame or the live video as MSE over a WebSocket (https://github.com/AlexxIT/go2rtc#module-api). go2rtc
//! itself stays unpublished: the web app reaches it only through Sentinela, after the sign-in.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::shared::lib::url::percent_encode;

/// How long a call of the API that only reads or changes go2rtc's state may take. A frame takes longer.
const API_TIMEOUT: Duration = Duration::from_secs(5);

/// The packets one stream has received since go2rtc opened it. Both counts start again when the stream reopens.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Traffic {
    pub stream: String,
    pub video_packets: u64,
    pub audio_packets: u64,
}

pub struct Go2rtc {
    client: reqwest::Client,
    /// For streams that last: no limit on the whole request, only on the silence between two reads.
    streaming: reqwest::Client,
    base: String,
}

/// A stream as fragmented MP4: H.264 and AAC, which go2rtc encodes from the cameras' PCMA by itself.
pub struct Mp4 {
    response: reqwest::Response,
}

/// Seconds a recorded stream may stay silent before it counts as broken.
const STREAM_SILENCE: Duration = Duration::from_secs(10);

/// One message of a live stream.
pub enum Frame {
    /// JSON, such as `{"type":"mse","value":"video/mp4; codecs=…"}`.
    Text(String),
    /// A piece of fragmented MP4.
    Binary(Vec<u8>),
}

/// The live video of one stream, as go2rtc sends it.
pub struct Live {
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl Go2rtc {
    /// `base` is the API's address, such as `http://127.0.0.1:1984`.
    pub fn new(base: &str) -> Self {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().expect("the HTTP client starts");
        let streaming =
            reqwest::Client::builder().connect_timeout(API_TIMEOUT).read_timeout(STREAM_SILENCE).build().expect("the HTTP client starts");
        Self { client, streaming, base: base.trim_end_matches('/').to_owned() }
    }

    /// The streams go2rtc keeps open by itself.
    pub async fn preloads(&self) -> Result<Vec<String>, String> {
        let body = self.get("/api/preload").await?;
        Ok(body.as_object().map(|preloads| preloads.keys().cloned().collect()).unwrap_or_default())
    }

    /// Opens a stream with its video and audio and keeps it open until [Go2rtc::unpreload].
    pub async fn preload(&self, stream: &str) -> Result<(), String> {
        let url = format!("{}/api/preload?src={}&video&audio", self.base, percent_encode(stream));
        let response =
            self.client.put(url).timeout(API_TIMEOUT).send().await.map_err(|error| format!("go2rtc can't be reached: {error}"))?;
        if response.status().is_success() {
            return Ok(());
        }
        // go2rtc opens the stream first and then writes it into its config file. A read-only config, as in the
        // stack, fails only the second step: the stream is open all the same.
        let status = response.status();
        if self.preloads().await?.iter().any(|name| name == stream) {
            return Ok(());
        }
        let text = response.text().await.unwrap_or_default();
        Err(format!("go2rtc can't open {stream}: {status} {}", text.trim()))
    }

    /// Lets go2rtc close a stream when nobody else watches it.
    pub async fn unpreload(&self, stream: &str) -> Result<(), String> {
        let url = format!("{}/api/preload?src={}", self.base, percent_encode(stream));
        let response =
            self.client.delete(url).timeout(API_TIMEOUT).send().await.map_err(|error| format!("go2rtc can't be reached: {error}"))?;
        if response.status().is_success() || !self.preloads().await?.iter().any(|name| name == stream) {
            return Ok(());
        }
        Err(format!("go2rtc can't close {stream}: {}", response.status()))
    }

    /// Every stream's packets, by the kind of each track's codec.
    pub async fn traffic(&self) -> Result<Vec<Traffic>, String> {
        let body = self.get("/api/streams").await?;
        let Some(streams) = body.as_object() else { return Err("go2rtc answered /api/streams with something else than a map".into()) };
        Ok(streams
            .iter()
            .map(|(name, stream)| {
                let mut traffic = Traffic { stream: name.clone(), ..Traffic::default() };
                let receivers = stream
                    .get("producers")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|producer| producer.get("receivers").and_then(Value::as_array))
                    .flatten();
                for receiver in receivers {
                    let packets = receiver.get("packets").and_then(Value::as_u64).unwrap_or(0);
                    match receiver.get("codec").map(codec_kind) {
                        Some(Kind::Video) => traffic.video_packets += packets,
                        Some(Kind::Audio) => traffic.audio_packets += packets,
                        _ => {}
                    }
                }
                traffic
            })
            .collect())
    }

    /// A JPEG of the stream's current picture. go2rtc dials the camera if nobody watches it yet, which takes a
    /// few seconds.
    pub async fn frame(&self, stream: &str) -> Result<Vec<u8>, String> {
        let url = format!("{}/api/frame.jpeg?src={}", self.base, percent_encode(stream));
        let response = self.client.get(url).send().await.map_err(|error| format!("go2rtc: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("go2rtc answered {} for a frame of {stream}", response.status()));
        }
        Ok(response.bytes().await.map_err(|error| format!("go2rtc: {error}"))?.to_vec())
    }

    /// Opens a stream as fragmented MP4. go2rtc dials the camera if nobody watches it yet, and starts with a key
    /// frame.
    pub async fn mp4(&self, stream: &str) -> Result<Mp4, String> {
        let url = format!("{}/api/stream.mp4?src={}", self.base, percent_encode(stream));
        let response = self.streaming.get(url).send().await.map_err(|error| format!("go2rtc: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("go2rtc answered {} for the MP4 of {stream}", response.status()));
        }
        Ok(Mp4 { response })
    }

    /// Opens the stream's WebSocket.
    pub async fn live(&self, stream: &str) -> Result<Live, String> {
        let base = self.base.replacen("http", "ws", 1);
        let url = format!("{base}/api/ws?src={}", percent_encode(stream));
        let (socket, _) = tokio::time::timeout(Duration::from_secs(10), tokio_tungstenite::connect_async(url))
            .await
            .map_err(|_| "go2rtc didn't open the WebSocket within 10 s".to_owned())?
            .map_err(|error| format!("go2rtc's WebSocket: {error}"))?;
        Ok(Live { socket })
    }

    async fn get(&self, path: &str) -> Result<Value, String> {
        let response = self
            .client
            .get(format!("{}{path}", self.base))
            .timeout(API_TIMEOUT)
            .send()
            .await
            .map_err(|error| format!("go2rtc can't be reached: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("go2rtc answered {path} with {}", response.status()));
        }
        let text = response.text().await.map_err(|error| format!("go2rtc's answer to {path} broke off: {error}"))?;
        serde_json::from_str(&text).map_err(|error| format!("go2rtc's answer to {path} isn't JSON: {error}"))
    }
}

enum Kind {
    Video,
    Audio,
    Other,
}

/// go2rtc writes a codec as text, `H264` or `PCMA/8000`, or as an object with `codec_name` and, in 1.11,
/// `codec_type`.
fn codec_kind(codec: &Value) -> Kind {
    // go2rtc 1.11 names the type beside FFmpeg's codec name (pcm_alaw, h264): the type settles it.
    match codec.get("codec_type").and_then(Value::as_str) {
        Some("video") => return Kind::Video,
        Some("audio") => return Kind::Audio,
        _ => {}
    }
    let name = codec.as_str().or_else(|| codec.get("codec_name").and_then(Value::as_str)).unwrap_or("");
    match name.split('/').next().unwrap_or("").to_ascii_uppercase().as_str() {
        "H264" | "H265" | "VP8" | "VP9" | "AV1" | "JPEG" | "RAW" => Kind::Video,
        "PCMU" | "PCMA" | "MPEG4-GENERIC" | "AAC" | "OPUS" | "G722" | "MPA" | "MP3" | "L16" | "PCM" | "PCML" | "ELD" | "FLAC" => {
            Kind::Audio
        }
        _ => Kind::Other,
    }
}

impl Mp4 {
    /// The next bytes, or none once go2rtc ends the stream.
    pub async fn chunk(&mut self) -> Result<Option<Vec<u8>>, String> {
        let chunk = self.response.chunk().await.map_err(|error| format!("go2rtc's MP4 broke off: {error}"))?;
        Ok(chunk.map(|bytes| bytes.to_vec()))
    }
}

impl Live {
    /// The next message, or none once go2rtc closes.
    pub async fn recv(&mut self) -> Option<Result<Frame, String>> {
        loop {
            return match self.socket.next().await? {
                Ok(Message::Text(text)) => Some(Ok(Frame::Text(text.to_string()))),
                Ok(Message::Binary(data)) => Some(Ok(Frame::Binary(data.to_vec()))),
                Ok(Message::Close(_)) => None,
                Ok(_) => continue,
                Err(error) => Some(Err(format!("go2rtc's WebSocket: {error}"))),
            };
        }
    }

    /// Passes on a viewer's request for MSE, `{"type":"mse","value":"avc,mp4a"}`. Anything else of go2rtc's API,
    /// such as WebRTC or a new stream's source, never reaches it: false.
    pub async fn request_mse(&mut self, text: &str) -> Result<bool, String> {
        let is_mse = serde_json::from_str::<serde_json::Value>(text)
            .is_ok_and(|request| request.get("type").and_then(|kind| kind.as_str()) == Some("mse"));
        if !is_mse {
            return Ok(false);
        }
        self.socket.send(Message::text(text)).await.map_err(|error| format!("go2rtc's WebSocket: {error}"))?;
        Ok(true)
    }

    pub async fn close(mut self) {
        let _ = self.socket.close(None).await;
    }
}
