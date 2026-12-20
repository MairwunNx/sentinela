use crate::entities::chat_user;
use crate::entities::session::{self, Opened};
use crate::shared::infra::config::TelegramUser;
use crate::shared::infra::db::Db;
use crate::shared::infra::telegram_login::verify_init_data;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::secret::Secret;
use crate::shared::lib::time::now_ms;

/// Signs in whoever opened the Mini App: Telegram signed the launch data with the bot's token, and the account is
/// in `telegram.users`.
pub struct SignInMiniApp {
    db: Db,
    bot_token: Option<Secret>,
    users: Vec<TelegramUser>,
    max_age_s: i64,
    ttl_ms: i64,
}

impl SignInMiniApp {
    pub fn new(db: Db, bot_token: Option<Secret>, users: Vec<TelegramUser>, max_age_s: i64, ttl_ms: i64) -> Self {
        Self { db, bot_token, users, max_age_s, ttl_ms }
    }

    pub async fn run(&self, init_data: &str) -> Result<Opened, AppError> {
        let token = self.bot_token.as_ref().ok_or_else(|| AppError::Unauthorized("no bot token, so no sign-in".into()))?;
        let identity = verify_init_data(token, init_data, self.max_age_s).map_err(|why| {
            tracing::warn!("Mini App sign-in refused: {why}");
            AppError::Unauthorized("the Mini App's launch data didn't check out: open it again from the bot".into())
        })?;
        let mut tx = self.db.begin().await?;
        let bound = chat_user::read(&mut tx, "telegram", &identity.id.to_string()).await?.and_then(|user| user.listed_as);
        let Some(role) = session::role_of(&self.users, identity.id, bound.as_deref()) else {
            tracing::warn!(user_id = identity.id, "Mini App sign-in of an account nobody listed");
            return Err(AppError::Forbidden(
                "this Telegram account isn't on the list, or its listed username hasn't pressed Start in the bot yet".into(),
            ));
        };
        let now = now_ms();
        session::delete_expired(&mut tx, now).await?;
        let opened = session::open(&mut tx, identity.id, identity.username, role, now, self.ttl_ms).await?;
        tx.commit().await?;
        tracing::info!(user_id = opened.session.user_id, role = role.as_str(), "Signed in through the Mini App");
        Ok(opened)
    }
}
