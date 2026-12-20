use std::sync::Arc;

use crate::entities::chat_user;
use crate::entities::session::{self, Opened};
use crate::shared::infra::config::TelegramUser;
use crate::shared::infra::db::Db;
use crate::shared::infra::telegram_login::TelegramOidc;
use crate::shared::lib::crypto::same;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// Finishes the sign-in in a browser: the state matches the one this browser started with, Telegram trades the
/// code for a signed `id_token`, and the account is in `telegram.users`.
pub struct FinishBrowserSignIn {
    db: Db,
    oidc: Option<(Arc<TelegramOidc>, String)>,
    users: Vec<TelegramUser>,
    ttl_ms: i64,
}

/// What came back from Telegram, and what the browser kept since the start.
pub struct Callback<'a> {
    pub code: &'a str,
    pub state: &'a str,
    pub kept_state: &'a str,
    pub verifier: &'a str,
}

impl FinishBrowserSignIn {
    pub fn new(db: Db, oidc: Option<(Arc<TelegramOidc>, String)>, users: Vec<TelegramUser>, ttl_ms: i64) -> Self {
        Self { db, oidc, users, ttl_ms }
    }

    pub async fn run(&self, callback: Callback<'_>) -> Result<Opened, AppError> {
        let (oidc, redirect_uri) = self.oidc.as_ref().ok_or_else(|| AppError::NotFound("the sign-in in a browser is off".into()))?;
        if callback.kept_state.is_empty() || !same(callback.state.as_bytes(), callback.kept_state.as_bytes()) {
            return Err(AppError::Unauthorized("the sign-in didn't start in this browser, or took too long: start again".into()));
        }
        let identity = oidc.finish(callback.code, callback.verifier, redirect_uri).await.map_err(|why| {
            tracing::warn!("Browser sign-in refused: {why}");
            AppError::Unauthorized("Telegram didn't confirm the sign-in: start again".into())
        })?;
        let mut tx = self.db.begin().await?;
        let bound = chat_user::read(&mut tx, "telegram", &identity.id.to_string()).await?.and_then(|user| user.listed_as);
        let Some(role) = session::role_of(&self.users, identity.id, bound.as_deref()) else {
            tracing::warn!(user_id = identity.id, "Browser sign-in of an account nobody listed");
            return Err(AppError::Forbidden(
                "this Telegram account isn't on the list, or its listed username hasn't pressed Start in the bot yet".into(),
            ));
        };
        let now = now_ms();
        session::delete_expired(&mut tx, now).await?;
        let opened = session::open(&mut tx, identity.id, identity.username, role, now, self.ttl_ms).await?;
        tx.commit().await?;
        tracing::info!(user_id = opened.session.user_id, role = role.as_str(), "Signed in through a browser");
        Ok(opened)
    }
}
