use crate::entities::incident_still::{self, IncidentStill};
use crate::shared::infra::db::Tx;

/// The stills of the intrusion that began at `since`, in the order they were taken.
pub async fn of_intrusion(tx: &mut Tx, since: i64) -> sqlx::Result<Vec<IncidentStill>> {
    let rows = tx
        .query(
            "SELECT s.id, s.incident_id, s.camera, s.taken_at, s.object_key, s.bytes, s.uploaded_at FROM incident_stills s JOIN incidents i ON i.id = s.incident_id WHERE i.intrusion_at = ? ORDER BY s.taken_at, s.id",
        )
        .bind(since)
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(incident_still::from_row).collect()
}
