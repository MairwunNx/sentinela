use crate::shared::infra::db::Tx;

/// Drops every session that has ended: each sign-in clears what the earlier ones left.
pub async fn delete_expired(tx: &mut Tx, now: i64) -> sqlx::Result<u64> {
    let done = tx.query("DELETE FROM sessions WHERE expires_at <= ?").bind(now).execute(tx.conn()).await?;
    Ok(done.rows_affected())
}
