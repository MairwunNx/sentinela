use std::sync::Arc;

use crate::shared::infra::telegram_login::{Started, TelegramOidc};
use crate::shared::lib::crypto::random_token;
use crate::shared::lib::errors::AppError;

/// Starts the sign-in in a browser: Telegram's page, with a fresh state and PKCE verifier for the callback.
pub struct BeginBrowserSignIn {
    /// None until the bot's token, `telegram.login_secret`, and `web.public_url` are all set.
    oidc: Option<(Arc<TelegramOidc>, String)>,
}

impl BeginBrowserSignIn {
    /// `oidc` is the client and the callback's address.
    pub fn new(oidc: Option<(Arc<TelegramOidc>, String)>) -> Self {
        Self { oidc }
    }

    pub fn run(&self) -> Result<Started, AppError> {
        let (oidc, redirect_uri) = self.oidc.as_ref().ok_or_else(|| {
            AppError::NotFound("the sign-in in a browser is off: it needs telegram.login_secret and web.public_url".into())
        })?;
        Ok(oidc.start(redirect_uri, random_token(24), random_token(48)))
    }
}
