//! go2rtc's API: a still frame of a stream, and its live video as MSE over a WebSocket
//! (https://github.com/AlexxIT/go2rtc#module-api). go2rtc itself stays unpublished: the web app reaches it only
//! through Sentinela, after the sign-in.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::shared::lib::url::percent_encode;

pub struct Go2rtc {
    http: reqwest::Client,
    base: String,
}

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
    /// `base` is the API's address, such as `http://wg:1984`.
    pub fn new(base: &str) -> Self {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().expect("the HTTP client builds");
        Self { http, base: base.trim_end_matches('/').to_owned() }
    }

    /// A JPEG of the stream's current picture. go2rtc dials the camera if nobody watches it yet, which takes a
    /// few seconds.
    pub async fn frame(&self, stream: &str) -> Result<Vec<u8>, String> {
        let url = format!("{}/api/frame.jpeg?src={}", self.base, percent_encode(stream));
        let response = self.http.get(url).send().await.map_err(|error| format!("go2rtc: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("go2rtc answered {} for a frame of {stream}", response.status()));
        }
        Ok(response.bytes().await.map_err(|error| format!("go2rtc: {error}"))?.to_vec())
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
