use crate::shared::infra::db::Tx;
use crate::shared::infra::events::Event;

/// Keeps an event, in the incident that took it, if any.
pub async fn create(tx: &mut Tx, event: &Event, incident_id: Option<i64>) -> sqlx::Result<()> {
    tx.query(
        "INSERT INTO events (at, source, camera, zone, kind, confidence, severity, detail, incident_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(event.at)
    .bind(event.source.clone())
    .bind(event.camera.clone())
    .bind(event.zone.clone())
    .bind(event.kind.as_str())
    .bind(f64::from(event.confidence))
    .bind(event.severity.as_str())
    .bind(event.detail.clone())
    .bind(incident_id)
    .execute(tx.conn())
    .await?;
    Ok(())
}
