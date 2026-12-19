use sqlx::Row;

use crate::shared::infra::db::Tx;

/// The newest message of an incident on a channel for a recipient, unless that message is closed: its ID and the
/// severity it shows.
pub async fn open_message(tx: &mut Tx, incident: &str, channel: &str, recipient: &str) -> sqlx::Result<Option<(String, String)>> {
    let row = tx
        .query(
            "SELECT message_id, status, severity FROM deliveries
             WHERE incident = ? AND channel = ? AND recipient = ? AND message_id IS NOT NULL
             ORDER BY id DESC LIMIT 1",
        )
        .bind(incident.to_owned())
        .bind(channel.to_owned())
        .bind(recipient.to_owned())
        .fetch_optional(tx.conn())
        .await?;
    let Some(row) = row else { return Ok(None) };
    let status: String = row.try_get("status")?;
    if status == "closed" {
        return Ok(None);
    }
    Ok(Some((row.try_get("message_id")?, row.try_get("severity")?)))
}
