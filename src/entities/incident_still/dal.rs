use sqlx::Row;
use sqlx::any::AnyRow;

use super::model::{IncidentStill, NewStill};
use crate::shared::infra::db::Tx;

/// Adds a still that waits in the upload queue.
pub async fn create(tx: &mut Tx, still: &NewStill) -> sqlx::Result<()> {
    tx.query("INSERT INTO incident_stills (incident_id, camera, taken_at, object_key, bytes) VALUES (?, ?, ?, ?, ?)")
        .bind(still.incident_id)
        .bind(still.camera.clone())
        .bind(still.taken_at)
        .bind(still.key.clone())
        .bind(still.bytes)
        .execute(tx.conn())
        .await?;
    Ok(())
}

pub async fn find(tx: &mut Tx, id: i64) -> sqlx::Result<Option<IncidentStill>> {
    let row = tx
        .query("SELECT id, incident_id, camera, taken_at, object_key, bytes, uploaded_at FROM incident_stills WHERE id = ?")
        .bind(id)
        .fetch_optional(tx.conn())
        .await?;
    row.as_ref().map(from_row).transpose()
}

pub async fn set_uploaded(tx: &mut Tx, id: i64, at: i64) -> sqlx::Result<()> {
    tx.query("UPDATE incident_stills SET uploaded_at = ? WHERE id = ?").bind(at).bind(id).execute(tx.conn()).await?;
    Ok(())
}

pub async fn delete(tx: &mut Tx, id: i64) -> sqlx::Result<()> {
    tx.query("DELETE FROM incident_stills WHERE id = ?").bind(id).execute(tx.conn()).await?;
    Ok(())
}

/// A row of `incident_stills` read with every column, for the queries of the features too.
pub fn from_row(row: &AnyRow) -> sqlx::Result<IncidentStill> {
    Ok(IncidentStill {
        id: row.try_get("id")?,
        incident_id: row.try_get("incident_id")?,
        camera: row.try_get("camera")?,
        taken_at: row.try_get("taken_at")?,
        key: row.try_get("object_key")?,
        bytes: row.try_get("bytes")?,
        uploaded_at: row.try_get("uploaded_at")?,
    })
}
