use sqlx::Row;

use crate::entities::incident::{self, Incident};
use crate::shared::infra::db::Tx;

/// A clip an incident sent.
pub struct ClipRow {
    pub incident_id: i64,
    pub camera: String,
    pub stream: String,
    pub from_at: i64,
    pub to_at: i64,
}

/// A still an incident kept.
pub struct StillRow {
    pub id: i64,
    pub incident_id: i64,
    pub camera: String,
    pub taken_at: i64,
}

/// The newest incidents first, opened before `before`, at most `limit`.
pub async fn newest(tx: &mut Tx, before: i64, limit: i64) -> sqlx::Result<Vec<Incident>> {
    let rows = tx
        .query(
            "SELECT id, kind, opened_at, last_at, closed_at, severity, status, summary, cameras, sound_at, sound_camera, intrusion_at, warned_at, clips_at, acked_at, acked_by, disarmed_at, disarmed_by FROM incidents WHERE opened_at < ? ORDER BY opened_at DESC, id DESC LIMIT ?",
        )
        .bind(before)
        .bind(limit)
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(incident::from_row).collect()
}

/// The clips of the incidents opened in `from`–`to`, one query for the page.
pub async fn clips(tx: &mut Tx, from: i64, to: i64) -> sqlx::Result<Vec<ClipRow>> {
    let rows = tx
        .query(
            "SELECT c.incident_id, c.camera, c.stream, c.from_at, c.to_at FROM incident_clips c JOIN incidents i ON i.id = c.incident_id WHERE i.opened_at >= ? AND i.opened_at <= ? ORDER BY c.from_at",
        )
        .bind(from)
        .bind(to)
        .fetch_all(tx.conn())
        .await?;
    rows.into_iter()
        .map(|row| {
            Ok(ClipRow {
                incident_id: row.try_get("incident_id")?,
                camera: row.try_get("camera")?,
                stream: row.try_get("stream")?,
                from_at: row.try_get("from_at")?,
                to_at: row.try_get("to_at")?,
            })
        })
        .collect()
}

/// The stills of the incidents opened in `from`–`to`, one query for the page.
pub async fn stills(tx: &mut Tx, from: i64, to: i64) -> sqlx::Result<Vec<StillRow>> {
    let rows = tx
        .query(
            "SELECT s.id, s.incident_id, s.camera, s.taken_at FROM incident_stills s JOIN incidents i ON i.id = s.incident_id WHERE i.opened_at >= ? AND i.opened_at <= ? ORDER BY s.taken_at, s.id",
        )
        .bind(from)
        .bind(to)
        .fetch_all(tx.conn())
        .await?;
    rows.into_iter()
        .map(|row| {
            Ok(StillRow {
                id: row.try_get("id")?,
                incident_id: row.try_get("incident_id")?,
                camera: row.try_get("camera")?,
                taken_at: row.try_get("taken_at")?,
            })
        })
        .collect()
}
