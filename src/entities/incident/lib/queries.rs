use super::super::dal::from_row;
use super::super::model::Incident;
use crate::shared::infra::db::Tx;

/// The incidents still open, the oldest first. Seldom more than one: the home is one place.
pub async fn open(tx: &mut Tx) -> sqlx::Result<Vec<Incident>> {
    let rows = tx
        .query(
            "SELECT id, kind, opened_at, last_at, closed_at, severity, status, summary, cameras, sound_at, sound_camera, intrusion_at, warned_at, clips_at, acked_at, acked_by, disarmed_at, disarmed_by FROM incidents WHERE closed_at IS NULL AND kind IS NOT NULL ORDER BY opened_at, id",
        )
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(from_row).collect()
}

/// The open incident of the intrusion that began at `since`.
pub async fn of_intrusion(tx: &mut Tx, since: i64) -> sqlx::Result<Option<Incident>> {
    Ok(open(tx).await?.into_iter().find(|incident| incident.intrusion_at == Some(since)))
}
