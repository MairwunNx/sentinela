use sqlx::Row;

use super::model::{Role, Session};
use crate::shared::infra::db::Tx;

pub async fn create(tx: &mut Tx, session: &Session) -> sqlx::Result<()> {
    tx.query("INSERT INTO sessions (id, user_id, username, role, created_at, expires_at) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(session.id.clone())
        .bind(session.user_id)
        .bind(session.username.clone())
        .bind(session.role.as_str())
        .bind(session.created_at)
        .bind(session.expires_at)
        .execute(tx.conn())
        .await?;
    Ok(())
}

pub async fn read(tx: &mut Tx, id: &str) -> sqlx::Result<Option<Session>> {
    let row = tx
        .query("SELECT id, user_id, username, role, created_at, expires_at FROM sessions WHERE id = ?")
        .bind(id.to_owned())
        .fetch_optional(tx.conn())
        .await?;
    row.map(|row| {
        let role: String = row.try_get("role")?;
        Ok(Session {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            username: row.try_get("username")?,
            role: Role::parse(&role).unwrap_or(Role::Viewer),
            created_at: row.try_get("created_at")?,
            expires_at: row.try_get("expires_at")?,
        })
    })
    .transpose()
}

pub async fn delete(tx: &mut Tx, id: &str) -> sqlx::Result<()> {
    tx.query("DELETE FROM sessions WHERE id = ?").bind(id.to_owned()).execute(tx.conn()).await?;
    Ok(())
}
