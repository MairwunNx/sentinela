use super::super::dal;
use super::super::model::{Role, Session};
use crate::shared::infra::db::Tx;
use crate::shared::lib::crypto::{random_token, sha256_hex};

/// A fresh session: the token goes to the browser once, the table keeps its hash.
pub struct Opened {
    pub token: String,
    pub session: Session,
}

/// Opens a session of `ttl_ms` for the account.
pub async fn open(tx: &mut Tx, user_id: i64, username: Option<String>, role: Role, now: i64, ttl_ms: i64) -> sqlx::Result<Opened> {
    let token = random_token(32);
    let session = Session { id: sha256_hex(token.as_bytes()), user_id, username, role, created_at: now, expires_at: now + ttl_ms };
    dal::create(tx, &session).await?;
    Ok(Opened { token, session })
}
