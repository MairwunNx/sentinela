use sqlx::Row;

use crate::shared::infra::db::Tx;

/// Who wrote to a channel: each person's ID and the username of `telegram.users` it binds.
pub async fn known(tx: &mut Tx, channel: &str) -> sqlx::Result<Vec<(String, Option<String>)>> {
    let rows =
        tx.query("SELECT user_id, listed_as FROM chat_users WHERE channel = ?").bind(channel.to_owned()).fetch_all(tx.conn()).await?;
    rows.iter().map(|row| Ok((row.try_get("user_id")?, row.try_get("listed_as")?))).collect()
}
