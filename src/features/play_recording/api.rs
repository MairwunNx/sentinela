use std::fmt::Write;
use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use super::action::{Piece, PlayRecording};
use crate::entities::audit::Actor;
use crate::entities::segment::Stream;
use crate::entities::session::SignedIn;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::utc_iso_ms;

#[derive(Deserialize)]
pub struct ArchiveQuery {
    /// Milliseconds since the Unix epoch.
    from: i64,
    to: i64,
    /// `sub`, the default, or `main`.
    stream: Option<String>,
}

/// `GET /api/cameras/{name}/archive.m3u8?from=…&to=…&stream=sub`: an HLS playlist of the recording, for hls.js or
/// Safari's own player. Each run without a break starts with its init and its date.
pub async fn handle(
    State(play_recording): State<Arc<PlayRecording>>,
    Extension(signed_in): Extension<SignedIn>,
    Path(name): Path<String>,
    query: Result<Query<ArchiveQuery>, QueryRejection>,
) -> Result<Response, AppError> {
    let Query(query) = query.map_err(|error| AppError::InvalidInput(error.body_text()))?;
    let stream = match query.stream.as_deref() {
        None => Stream::Sub,
        Some(text) => Stream::parse(text).ok_or_else(|| AppError::InvalidInput("stream: main or sub".into()))?,
    };
    let pieces = play_recording.run(Actor::Web, &signed_in.user_id.to_string(), &name, stream, query.from, query.to).await?;
    Ok(([(header::CONTENT_TYPE, "application/vnd.apple.mpegurl"), (header::CACHE_CONTROL, "no-store")], playlist(&pieces)).into_response())
}

fn playlist(pieces: &[Piece]) -> String {
    let longest = pieces.iter().map(|piece| piece.duration_ms).max().unwrap_or(1000);
    let mut text = format!(
        "#EXTM3U\n#EXT-X-VERSION:7\n#EXT-X-PLAYLIST-TYPE:VOD\n#EXT-X-INDEPENDENT-SEGMENTS\n#EXT-X-TARGETDURATION:{}\n#EXT-X-MEDIA-SEQUENCE:0\n",
        (longest + 999) / 1000
    );
    for (index, piece) in pieces.iter().enumerate() {
        if piece.starts {
            if index > 0 {
                text.push_str("#EXT-X-DISCONTINUITY\n");
            }
            let _ = writeln!(text, "#EXT-X-MAP:URI=\"/api/recordings/segments/{}/init\"", piece.id);
            let _ = writeln!(text, "#EXT-X-PROGRAM-DATE-TIME:{}", utc_iso_ms(piece.started_at));
        }
        let _ = writeln!(text, "#EXTINF:{:.3},\n/api/recordings/segments/{}", piece.duration_ms as f64 / 1000.0, piece.id);
    }
    text.push_str("#EXT-X-ENDLIST\n");
    text
}
