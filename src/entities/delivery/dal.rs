use super::model::Delivery;
use crate::shared::infra::db::Tx;

pub async fn create(tx: &mut Tx, delivery: &Delivery) -> sqlx::Result<()> {
    tx.query(
        "INSERT INTO deliveries (at, incident, channel, recipient, severity, status, message_id, attempts, error)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(delivery.at)
    .bind(delivery.incident.clone())
    .bind(delivery.channel.clone())
    .bind(delivery.recipient.clone())
    .bind(delivery.severity)
    .bind(delivery.status.as_str())
    .bind(delivery.message_id.clone())
    .bind(i64::from(delivery.attempts))
    .bind(delivery.error.clone())
    .execute(tx.conn())
    .await?;
    Ok(())
}
