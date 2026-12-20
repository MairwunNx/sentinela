use crate::entities::segment::{self, Segment, Stream};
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
    rows.iter().map(segment::from_row).collect()
}
