use sqlx::Row;
use sqlx::any::AnyRow;

use super::model::ChatUser;
use crate::shared::infra::db::Tx;

pub async fn read(tx: &mut Tx, channel: &str, user_id: &str) -> sqlx::Result<Option<ChatUser>> {
    let row = tx
        .query("SELECT channel, user_id, username, listed_as, first_seen, last_seen FROM chat_users WHERE channel = ? AND user_id = ?")
        .bind(channel.to_owned())
        .bind(user_id.to_owned())
        .fetch_optional(tx.conn())
        .await?;
    row.map(|row| from_row(&row)).transpose()
}

/// The person bound to a username of `telegram.users`, by its unique key.
pub async fn read_listed(tx: &mut Tx, channel: &str, listed_as: &str) -> sqlx::Result<Option<ChatUser>> {
    let row = tx
        .query("SELECT channel, user_id, username, listed_as, first_seen, last_seen FROM chat_users WHERE channel = ? AND listed_as = ?")
        .bind(channel.to_owned())
        .bind(listed_as.to_ascii_lowercase())
        .fetch_optional(tx.conn())
        .await?;
    row.map(|row| from_row(&row)).transpose()
}

pub async fn create(tx: &mut Tx, user: &ChatUser) -> sqlx::Result<()> {
    tx.query("INSERT INTO chat_users (channel, user_id, username, listed_as, first_seen, last_seen) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(user.channel.clone())
        .bind(user.user_id.clone())
        .bind(user.username.clone())
        .bind(user.listed_as.clone())
        .bind(user.first_seen)
        .bind(user.last_seen)
        .execute(tx.conn())
        .await?;
    Ok(())
}

pub async fn update(tx: &mut Tx, user: &ChatUser) -> sqlx::Result<()> {
    tx.query("UPDATE chat_users SET username = ?, listed_as = ?, last_seen = ? WHERE channel = ? AND user_id = ?")
        .bind(user.username.clone())
        .bind(user.listed_as.clone())
        .bind(user.last_seen)
        .bind(user.channel.clone())
        .bind(user.user_id.clone())
        .execute(tx.conn())
        .await?;
    Ok(())
}

pub(super) fn from_row(row: &AnyRow) -> sqlx::Result<ChatUser> {
    Ok(ChatUser {
        channel: row.try_get("channel")?,
        user_id: row.try_get("user_id")?,
        username: row.try_get("username")?,
        listed_as: row.try_get("listed_as")?,
        first_seen: row.try_get("first_seen")?,
        last_seen: row.try_get("last_seen")?,
    })
}
