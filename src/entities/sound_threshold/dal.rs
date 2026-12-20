use sqlx::Row;

use super::model::SoundThreshold;
use crate::shared::infra::db::Tx;

pub async fn list(tx: &mut Tx) -> sqlx::Result<Vec<SoundThreshold>> {
    let rows = tx.query("SELECT camera, excess_db, set_at, actor FROM sound_thresholds ORDER BY camera").fetch_all(tx.conn()).await?;
    rows.iter()
        .map(|row| {
            Ok(SoundThreshold {
                camera: row.try_get("camera")?,
                excess_db: row.try_get("excess_db")?,
                set_at: row.try_get("set_at")?,
                actor: row.try_get("actor")?,
            })
        })
        .collect()
}

/// Saves the camera's threshold in place of the old one.
pub async fn put(tx: &mut Tx, threshold: &SoundThreshold) -> sqlx::Result<()> {
    delete(tx, &threshold.camera).await?;
    tx.query("INSERT INTO sound_thresholds (camera, excess_db, set_at, actor) VALUES (?, ?, ?, ?)")
        .bind(threshold.camera.clone())
        .bind(threshold.excess_db)
        .bind(threshold.set_at)
        .bind(threshold.actor.clone())
        .execute(tx.conn())
        .await?;
    Ok(())
}

pub async fn delete(tx: &mut Tx, camera: &str) -> sqlx::Result<()> {
    tx.query("DELETE FROM sound_thresholds WHERE camera = ?").bind(camera.to_owned()).execute(tx.conn()).await?;
    Ok(())
}
