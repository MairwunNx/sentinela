use crate::entities::user_language;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::text::Language;
use crate::shared::lib::time::now_ms;

/// Saves the language a person chose for the web app. Any role may choose: it changes nothing of the guard.
pub struct ChooseLanguage {
    db: Db,
}

impl ChooseLanguage {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    pub async fn run(&self, user_id: i64, language: Language) -> Result<Language, AppError> {
        let mut tx = self.db.begin().await?;
        user_language::put(&mut tx, user_id, language, now_ms()).await?;
        tx.commit().await?;
        Ok(language)
    }
}
