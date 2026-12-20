use crate::entities::incident_still::{self, IncidentStill};
use crate::shared::infra::db::Tx;

/// The stills that wait in the upload queue, the oldest first.
pub async fn waiting(tx: &mut Tx, limit: i64) -> sqlx::Result<Vec<IncidentStill>> {
    let rows = tx
        .query(
            "SELECT id, incident_id, camera, taken_at, object_key, bytes, uploaded_at FROM incident_stills WHERE uploaded_at IS NULL ORDER BY taken_at, id LIMIT ?",
        )
        .bind(limit)
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(incident_still::from_row).collect()
}

/// The stills of the incidents that closed before `before`, and of incidents gone from the database: their time is up.
pub async fn expired(tx: &mut Tx, before: i64, limit: i64) -> sqlx::Result<Vec<IncidentStill>> {
    let rows = tx
        .query(
            "SELECT s.id, s.incident_id, s.camera, s.taken_at, s.object_key, s.bytes, s.uploaded_at FROM incident_stills s LEFT JOIN incidents i ON i.id = s.incident_id WHERE i.id IS NULL OR (i.closed_at IS NOT NULL AND i.closed_at < ?) ORDER BY s.taken_at LIMIT ?",
        )
        .bind(before)
        .bind(limit)
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(incident_still::from_row).collect()
}
