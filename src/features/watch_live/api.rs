use std::sync::Arc;

use axum::Extension;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::response::Response;
use serde::Deserialize;

use super::action::WatchLive;
use crate::entities::session::SignedIn;
use crate::shared::infra::go2rtc::{Frame, Live};
use crate::shared::lib::errors::AppError;

#[derive(Deserialize)]
pub struct LiveQuery {
    #[serde(default)]
    sub: bool,
}

/// The largest message a browser may send: the MSE request is a few dozen bytes.
const MAX_REQUEST: usize = 1024;

/// `GET /api/cameras/{name}/live?sub=true`, a WebSocket: the browser sends `{"type":"mse","value":"avc,mp4a"}`,
/// then gets go2rtc's `{"type":"mse","value":"video/mp4; codecs=…"}` and the fragments of MP4 for a
/// MediaSource. go2rtc stays unpublished: the bytes pass through here.
pub async fn handle(
    State(watch_live): State<Arc<WatchLive>>,
    Extension(signed_in): Extension<SignedIn>,
    Path(name): Path<String>,
    Query(query): Query<LiveQuery>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, AppError> {
    let live = watch_live.run(&signed_in, &name, query.sub).await?;
    Ok(upgrade.max_message_size(MAX_REQUEST).on_upgrade(move |socket| relay(socket, live)))
}

/// Passes MP4 from go2rtc to the browser and the browser's MSE requests back, until either side closes. Anything
/// else the browser says goes nowhere.
async fn relay(mut browser: WebSocket, mut live: Live) {
    loop {
        tokio::select! {
            from_go2rtc = live.recv() => {
                let message = match from_go2rtc {
                    Some(Ok(Frame::Text(text))) => Message::text(text),
                    Some(Ok(Frame::Binary(data))) => Message::binary(data),
                    Some(Err(error)) => {
                        tracing::warn!("{error}");
                        break;
                    }
                    None => break,
                };
                if browser.send(message).await.is_err() {
                    break;
                }
            }
            from_browser = browser.recv() => match from_browser {
                Some(Ok(Message::Text(text))) => {
                    if live.request_mse(&text).await.is_err() {
                        break;
                    }
                }
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
        }
    }
    live.close().await;
    let _ = browser.send(Message::Close(None)).await;
}
