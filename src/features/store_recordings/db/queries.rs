use sqlx::Row;

use crate::entities::segment::{self, Segment};
use crate::shared::infra::db::Tx;

/// Every segment still in the upload queue, the oldest first.
pub async fn queued(tx: &mut Tx) -> sqlx::Result<Vec<Segment>> {
    let rows = tx
        .query(
            "SELECT id, camera, stream, path, init_path, started_at, duration_ms, bytes, sha256, pinned_until, uploaded_at FROM segments WHERE uploaded_at IS NULL ORDER BY started_at, id",
        )
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(segment::from_row).collect()
}

/// The bytes of every segment in the bucket, read once at the start: the action keeps the sum after that.
pub async fn uploaded_sizes(tx: &mut Tx) -> sqlx::Result<Vec<i64>> {
    let rows = tx.query("SELECT bytes FROM segments WHERE uploaded_at IS NOT NULL").fetch_all(tx.conn()).await?;
    rows.iter().map(|row| row.try_get("bytes")).collect()
}

/// Main-stream segments that ended before `before` and that no incident holds at `now`: out of the ring buffer.
pub async fn past_buffer(tx: &mut Tx, before: i64, now: i64, limit: i64) -> sqlx::Result<Vec<Segment>> {
    let rows = tx
        .query(
            "SELECT id, camera, stream, path, init_path, started_at, duration_ms, bytes, sha256, pinned_until, uploaded_at FROM segments WHERE stream = 'main' AND started_at + duration_ms < ? AND (pinned_until IS NULL OR pinned_until < ?) ORDER BY started_at LIMIT ?",
        )
        .bind(before)
        .bind(now)
        .bind(limit)
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(segment::from_row).collect()
}

/// The oldest segments in the bucket that no incident holds at `now`: the first to go over the budget.
pub async fn oldest_unpinned_uploaded(tx: &mut Tx, now: i64, limit: i64) -> sqlx::Result<Vec<Segment>> {
    let rows = tx
        .query(
            "SELECT id, camera, stream, path, init_path, started_at, duration_ms, bytes, sha256, pinned_until, uploaded_at FROM segments WHERE uploaded_at IS NOT NULL AND (pinned_until IS NULL OR pinned_until < ?) ORDER BY started_at LIMIT ?",
        )
        .bind(now)
        .bind(limit)
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(segment::from_row).collect()
}
