use sqlx::Row;
use sqlx::any::AnyRow;

use super::model::{NewSegment, Segment, Stream};
use crate::shared::infra::db::Tx;

/// Adds a segment that waits in the upload queue.
pub async fn create(tx: &mut Tx, segment: &NewSegment) -> sqlx::Result<()> {
    tx.query(
        "INSERT INTO segments (camera, stream, path, init_path, started_at, duration_ms, bytes, sha256, prev_sha256) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(segment.camera.clone())
    .bind(segment.stream.as_str())
    .bind(segment.path.clone())
    .bind(segment.init_path.clone())
    .bind(segment.started_at)
    .bind(segment.duration_ms)
    .bind(segment.bytes)
    .bind(segment.sha256.clone())
    .bind(segment.prev_sha256.clone())
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn find(tx: &mut Tx, id: i64) -> sqlx::Result<Option<Segment>> {
    let row = tx
        .query(
            "SELECT id, camera, stream, path, init_path, started_at, duration_ms, bytes, sha256, pinned_until, uploaded_at FROM segments WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(tx.conn())
        .await?;
    row.as_ref().map(from_row).transpose()
}

/// The segment whose key is `path`.
pub async fn find_by_path(tx: &mut Tx, path: &str) -> sqlx::Result<Option<Segment>> {
    let row = tx
        .query(
            "SELECT id, camera, stream, path, init_path, started_at, duration_ms, bytes, sha256, pinned_until, uploaded_at FROM segments WHERE path = ?",
        )
        .bind(path.to_owned())
        .fetch_optional(tx.conn())
        .await?;
    row.as_ref().map(from_row).transpose()
}

pub async fn set_uploaded(tx: &mut Tx, id: i64, at: i64) -> sqlx::Result<()> {
    tx.query("UPDATE segments SET uploaded_at = ? WHERE id = ?").bind(at).bind(id).execute(tx.conn()).await?;
    Ok(())
}

pub async fn delete(tx: &mut Tx, id: i64) -> sqlx::Result<()> {
    tx.query("DELETE FROM segments WHERE id = ?").bind(id).execute(tx.conn()).await?;
    Ok(())
}

/// A row of `segments` read with every column, for the queries of the features too.
pub fn from_row(row: &AnyRow) -> sqlx::Result<Segment> {
    let stream: String = row.try_get("stream")?;
    Ok(Segment {
        id: row.try_get("id")?,
        camera: row.try_get("camera")?,
        stream: Stream::parse(&stream).unwrap_or(Stream::Sub),
        path: row.try_get("path")?,
        init_path: row.try_get("init_path")?,
        started_at: row.try_get("started_at")?,
        duration_ms: row.try_get("duration_ms")?,
        bytes: row.try_get("bytes")?,
        sha256: row.try_get("sha256")?,
        pinned_until: row.try_get("pinned_until")?,
        uploaded_at: row.try_get("uploaded_at")?,
    })
}
