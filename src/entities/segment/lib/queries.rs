use super::super::dal::from_row;
use super::super::model::{Segment, Stream};
use super::clip::{MAX_CLIP_BYTES, total};
use crate::shared::infra::db::Tx;

/// One stream's segments of a camera that overlap `from`–`to`, in order.
pub async fn of_stream(tx: &mut Tx, camera: &str, stream: Stream, from: i64, to: i64) -> sqlx::Result<Vec<Segment>> {
    let rows = tx
        .query(
            "SELECT id, camera, stream, path, init_path, started_at, duration_ms, bytes, sha256, pinned_until, uploaded_at FROM segments WHERE camera = ? AND stream = ? AND started_at < ? AND started_at + duration_ms > ? ORDER BY started_at",
        )
        .bind(camera.to_owned())
        .bind(stream.as_str())
        .bind(to)
        .bind(from)
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(from_row).collect()
}

/// Holds every segment that overlaps `from`–`to` until `until`, or longer if something already holds it longer.
pub async fn pin(tx: &mut Tx, from: i64, to: i64, until: i64) -> sqlx::Result<u64> {
    let done = tx
        .query(
            "UPDATE segments SET pinned_until = ? WHERE started_at <= ? AND started_at + duration_ms >= ? AND (pinned_until IS NULL OR pinned_until < ?)",
        )
        .bind(until)
        .bind(to)
        .bind(from)
        .bind(until)
        .execute(tx.conn())
        .await?;
    Ok(done.rows_affected())
}

/// The same for one camera.
pub async fn pin_camera(tx: &mut Tx, camera: &str, from: i64, to: i64, until: i64) -> sqlx::Result<u64> {
    let done = tx
        .query(
            "UPDATE segments SET pinned_until = ? WHERE camera = ? AND started_at <= ? AND started_at + duration_ms >= ? AND (pinned_until IS NULL OR pinned_until < ?)",
        )
        .bind(until)
        .bind(camera.to_owned())
        .bind(to)
        .bind(from)
        .bind(until)
        .execute(tx.conn())
        .await?;
    Ok(done.rows_affected())
}

/// The segments a clip of `from`–`to` takes: the main stream when it fits in a clip, the substream when it doesn't.
pub async fn for_clip(tx: &mut Tx, camera: &str, from: i64, to: i64) -> sqlx::Result<(Stream, Vec<Segment>)> {
    let main = of_stream(tx, camera, Stream::Main, from, to).await?;
    if !main.is_empty() && total(&main) <= MAX_CLIP_BYTES {
        return Ok((Stream::Main, main));
    }
    Ok((Stream::Sub, of_stream(tx, camera, Stream::Sub, from, to).await?))
}
