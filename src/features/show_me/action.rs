use crate::entities::session::{self, SignedIn};
use crate::entities::{chat_user, user_language};
use crate::shared::infra::config::TelegramUser;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::text::Language;

/// Who is signed in, with the role, the language, and the CSRF token the web app sends with each change.
pub struct ShowMe {
    db: Db,
    users: Vec<TelegramUser>,
    /// `notify.language`.
    default_language: Language,
    /// Whether a browser can sign in, or only the Mini App.
    browser_sign_in: bool,
}

/// The person and what the web app may offer them.
pub struct Me {
    pub signed_in: SignedIn,
    pub language: Language,
    /// True when the person chose it in the web app, false when it comes from the config.
    pub language_chosen: bool,
    pub browser_sign_in: bool,
}

impl ShowMe {
    pub fn new(db: Db, users: Vec<TelegramUser>, default_language: Language, browser_sign_in: bool) -> Self {
        Self { db, users, default_language, browser_sign_in }
    }

    pub async fn run(&self, signed_in: SignedIn) -> Result<Me, AppError> {
        let mut tx = self.db.begin().await?;
        let chosen = user_language::read(&mut tx, signed_in.user_id).await?;
        let bound = chat_user::read(&mut tx, "telegram", &signed_in.user_id.to_string()).await?.and_then(|user| user.listed_as);
        tx.commit().await?;
        let language = chosen.unwrap_or_else(|| self.configured(&signed_in, bound.as_deref()));
        Ok(Me { signed_in, language, language_chosen: chosen.is_some(), browser_sign_in: self.browser_sign_in })
    }

    /// The language of the person's `telegram.users` entry, by ID or the username the bot bound, or else
    /// `notify.language`.
    fn configured(&self, signed_in: &SignedIn, bound: Option<&str>) -> Language {
        session::user_of(&self.users, signed_in.user_id, bound).and_then(|user| user.language).unwrap_or(self.default_language)
    }
}
