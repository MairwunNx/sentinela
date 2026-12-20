use sqlx::Row;
use sqlx::any::AnyRow;

use super::model::{Incident, Kind};
use crate::shared::infra::db::Tx;

/// Adds an open incident: its ID.
pub async fn create(tx: &mut Tx, incident: &Incident) -> sqlx::Result<i64> {
    tx.query(
        "INSERT INTO incidents (kind, opened_at, last_at, severity, status, summary, cameras, sound_at, sound_camera, intrusion_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(incident.kind.as_str())
    .bind(incident.opened_at)
    .bind(incident.last_at)
    .bind(incident.severity.clone())
    .bind(incident.status.clone())
    .bind(incident.summary.clone())
    .bind(incident.cameras.join(","))
    .bind(incident.sound_at)
    .bind(incident.sound_camera.clone())
    .bind(incident.intrusion_at)
    .execute(tx.conn())
    .await?;
    // The newest row of that moment: one writer opens incidents, the event handler.
    let row = tx
        .query("SELECT id FROM incidents WHERE opened_at = ? ORDER BY id DESC LIMIT 1")
        .bind(incident.opened_at)
        .fetch_one(tx.conn())
        .await?;
    row.try_get("id")
}

pub async fn update(tx: &mut Tx, incident: &Incident) -> sqlx::Result<()> {
    tx.query(
        "UPDATE incidents SET kind = ?, last_at = ?, closed_at = ?, severity = ?, status = ?, summary = ?, cameras = ?, sound_at = ?, sound_camera = ?, intrusion_at = ?, warned_at = ?, clips_at = ?, acked_at = ?, acked_by = ?, disarmed_at = ?, disarmed_by = ? WHERE id = ?",
    )
    .bind(incident.kind.as_str())
    .bind(incident.last_at)
    .bind(incident.closed_at)
    .bind(incident.severity.clone())
    .bind(incident.status.clone())
    .bind(incident.summary.clone())
    .bind(incident.cameras.join(","))
    .bind(incident.sound_at)
    .bind(incident.sound_camera.clone())
    .bind(incident.intrusion_at)
    .bind(incident.warned_at)
    .bind(incident.clips_at)
    .bind(incident.acked_at)
    .bind(incident.acked_by.clone())
    .bind(incident.disarmed_at)
    .bind(incident.disarmed_by.clone())
    .bind(incident.id)
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// A row of `incidents` read with every column, for the queries of the features too. A row of the release before
/// the detail columns reads as a closed intrusion.
pub fn from_row(row: &AnyRow) -> sqlx::Result<Incident> {
    let kind: Option<String> = row.try_get("kind")?;
    let opened_at: i64 = row.try_get("opened_at")?;
    let cameras: Option<String> = row.try_get("cameras")?;
    Ok(Incident {
        id: row.try_get("id")?,
        kind: kind.as_deref().and_then(Kind::parse).unwrap_or(Kind::Intrusion),
        opened_at,
        last_at: row.try_get::<Option<i64>, _>("last_at")?.unwrap_or(opened_at),
        closed_at: row.try_get("closed_at")?,
        severity: row.try_get("severity")?,
        status: row.try_get("status")?,
        summary: row.try_get("summary")?,
        cameras: cameras.unwrap_or_default().split(',').filter(|name| !name.is_empty()).map(str::to_owned).collect(),
        sound_at: row.try_get("sound_at")?,
        sound_camera: row.try_get("sound_camera")?,
        intrusion_at: row.try_get("intrusion_at")?,
        warned_at: row.try_get("warned_at")?,
        clips_at: row.try_get("clips_at")?,
        acked_at: row.try_get("acked_at")?,
        acked_by: row.try_get("acked_by")?,
        disarmed_at: row.try_get("disarmed_at")?,
        disarmed_by: row.try_get("disarmed_by")?,
    })
}
