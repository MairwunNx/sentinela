use crate::entities::segment::{self, Segment};
use crate::shared::infra::db::Tx;

/// The segments that overlap `from`–`to`, by camera, stream, and time.
pub async fn overlapping(tx: &mut Tx, from: i64, to: i64) -> sqlx::Result<Vec<Segment>> {
    let rows = tx
        .query(
            "SELECT id, camera, stream, path, init_path, started_at, duration_ms, bytes, sha256, pinned_until, uploaded_at FROM segments WHERE started_at < ? AND started_at + duration_ms > ? ORDER BY camera, stream, started_at",
        )
        .bind(to)
        .bind(from)
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(segment::from_row).collect()
}
