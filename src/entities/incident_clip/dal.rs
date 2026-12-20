use super::model::IncidentClip;
use crate::shared::infra::db::Tx;

pub async fn create(tx: &mut Tx, clip: &IncidentClip) -> sqlx::Result<()> {
    tx.query("INSERT INTO incident_clips (incident_id, camera, stream, from_at, to_at, bytes) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(clip.incident_id)
        .bind(clip.camera.clone())
        .bind(clip.stream.clone())
        .bind(clip.from_at)
        .bind(clip.to_at)
        .bind(clip.bytes)
        .execute(tx.conn())
        .await?;
    Ok(())
}
