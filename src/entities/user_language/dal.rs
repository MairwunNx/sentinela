use sqlx::Row;

use crate::shared::infra::db::Tx;
use crate::shared::lib::text::Language;

/// The language the Telegram user chose. An unknown code from a newer version reads as none.
pub async fn read(tx: &mut Tx, user_id: i64) -> sqlx::Result<Option<Language>> {
    let row = tx.query("SELECT language FROM user_languages WHERE user_id = ?").bind(user_id).fetch_optional(tx.conn()).await?;
    let Some(row) = row else { return Ok(None) };
    let code: String = row.try_get("language")?;
    Ok(Language::parse(&code))
}

/// Saves the choice in place of the old one.
pub async fn put(tx: &mut Tx, user_id: i64, language: Language, set_at: i64) -> sqlx::Result<()> {
    tx.query("DELETE FROM user_languages WHERE user_id = ?").bind(user_id).execute(tx.conn()).await?;
    tx.query("INSERT INTO user_languages (user_id, language, set_at) VALUES (?, ?, ?)")
        .bind(user_id)
        .bind(language.as_str().to_owned())
        .bind(set_at)
        .execute(tx.conn())
        .await?;
    Ok(())
}
