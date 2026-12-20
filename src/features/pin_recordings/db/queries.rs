use crate::shared::infra::db::Tx;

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
