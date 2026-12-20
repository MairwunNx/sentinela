use crate::entities::chat_user;
use crate::entities::session::{self, SignedIn};
use crate::shared::infra::config::TelegramUser;
use crate::shared::infra::db::Db;
use crate::shared::lib::crypto::{csrf_token, sha256_hex};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// Finds who stands behind a session token. The role comes from `telegram.users` as it is now: an account taken
/// off the list loses its sessions at the next request.
pub struct Authenticate {
    db: Db,
    users: Vec<TelegramUser>,
}

impl Authenticate {
    pub fn new(db: Db, users: Vec<TelegramUser>) -> Self {
        Self { db, users }
    }

    pub async fn run(&self, token: &str) -> Result<SignedIn, AppError> {
        let id = sha256_hex(token.as_bytes());
        let mut tx = self.db.begin().await?;
        let Some(found) = session::read(&mut tx, &id).await? else {
            return Err(AppError::Unauthorized("sign in first".into()));
        };
        let bound = chat_user::read(&mut tx, "telegram", &found.user_id.to_string()).await?.and_then(|user| user.listed_as);
        let role = session::role_of(&self.users, found.user_id, bound.as_deref());
        let Some(role) = role.filter(|_| found.expires_at > now_ms()) else {
            session::delete(&mut tx, &id).await?;
            tx.commit().await?;
            return Err(AppError::Unauthorized("the sign-in has ended: sign in again".into()));
        };
        tx.commit().await?;
        Ok(SignedIn {
            session_id: found.id,
            user_id: found.user_id,
            username: found.username,
            role,
            expires_at: found.expires_at,
            csrf: csrf_token(token),
        })
    }
}
