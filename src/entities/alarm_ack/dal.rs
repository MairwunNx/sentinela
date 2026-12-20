use sqlx::Row;

use super::model::AlarmAck;
use crate::shared::infra::db::Tx;

pub async fn read(tx: &mut Tx, since: i64) -> sqlx::Result<Option<AlarmAck>> {
    let row = tx.query("SELECT since, at, user_id, name FROM alarm_acks WHERE since = ?").bind(since).fetch_optional(tx.conn()).await?;
    row.map(|row| {
        Ok(AlarmAck { since: row.try_get("since")?, at: row.try_get("at")?, user_id: row.try_get("user_id")?, name: row.try_get("name")? })
    })
    .transpose()
}

pub async fn create(tx: &mut Tx, ack: &AlarmAck) -> sqlx::Result<()> {
    tx.query("INSERT INTO alarm_acks (since, at, user_id, name) VALUES (?, ?, ?, ?)")
        .bind(ack.since)
        .bind(ack.at)
        .bind(ack.user_id.clone())
        .bind(ack.name.clone())
        .execute(tx.conn())
        .await?;
    Ok(())
}
