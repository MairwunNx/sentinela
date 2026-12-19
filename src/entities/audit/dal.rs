use super::model::AuditEntry;
use crate::shared::infra::db::Tx;

pub async fn create(tx: &mut Tx, entry: &AuditEntry) -> sqlx::Result<()> {
    tx.query("INSERT INTO audit (at, actor, action, from_mode, to_mode, detail) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(entry.at)
        .bind(entry.actor.as_str())
        .bind(entry.action)
        .bind(entry.from_mode)
        .bind(entry.to_mode)
        .bind(entry.detail.clone())
        .execute(tx.conn())
        .await?;
    Ok(())
}
