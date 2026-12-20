use super::db::queries;
use crate::entities::session::Role;
use crate::shared::infra::config::TelegramUser;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;

/// One person of `telegram.users` and whether the bot can write to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipientState {
    /// The ID, or `@username` while it isn't bound.
    pub name: String,
    pub role: Role,
    /// False until they write to the bot: Telegram lets a bot write only to those who pressed /start.
    pub reachable: bool,
}

/// The people the bot serves, each with whether notifications reach them.
pub struct ListRecipients {
    db: Db,
    users: Vec<TelegramUser>,
}

impl ListRecipients {
    pub fn new(db: Db, users: Vec<TelegramUser>) -> Self {
        Self { db, users }
    }

    pub async fn run(&self) -> Result<Vec<RecipientState>, AppError> {
        let mut tx = self.db.begin().await?;
        let known = queries::known(&mut tx, "telegram").await?;
        tx.commit().await?;
        Ok(self
            .users
            .iter()
            .map(|user| {
                let row = match (user.id, &user.username) {
                    (Some(id), _) => known.iter().find(|(user_id, _)| *user_id == id.to_string()),
                    (None, Some(name)) => {
                        known.iter().find(|(_, listed_as)| listed_as.as_deref() == Some(name.to_ascii_lowercase().as_str()))
                    }
                    (None, None) => None,
                };
                let name = match (user.id, &user.username) {
                    (Some(id), _) => id.to_string(),
                    (None, Some(name)) => format!("@{name}"),
                    (None, None) => "?".to_owned(),
                };
                RecipientState { name, role: Role::from(user.role), reachable: row.is_some() }
            })
            .collect())
    }
}
