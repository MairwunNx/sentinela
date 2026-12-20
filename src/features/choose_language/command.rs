use super::action::ChooseLanguage;
use crate::shared::infra::notify::{Answer, Button, Language, Part, Text};
use crate::shared::lib::errors::AppError;

/// `/language` shows a button for each language, `/language es` or a press saves one.
pub async fn command(choose_language: &ChooseLanguage, user_id: i64, language: Option<Language>) -> Result<Answer, AppError> {
    let Some(language) = language else {
        let text = Text::new("🌐 Choose your language.", "🌐 Elige tu idioma.", "🌐 Выберите язык.");
        return Ok(Answer::part(Part::text(text).with_buttons(buttons())));
    };
    choose_language.run(user_id, language).await?;
    // The answer comes in the language just chosen, whatever the sender read before.
    let done = match language {
        Language::En => "Done: I'll write in English.",
        Language::Es => "Hecho: te escribiré en español.",
        Language::Ru => "Готово: буду писать по-русски.",
    };
    Ok(Answer::part(Part::text(Text::same(format!("🌐 {done}"))).with_buttons(buttons())).editing())
}

fn buttons() -> Vec<Vec<Button>> {
    vec![vec![
        Button::press(Text::same("🇬🇧 English"), "language-en"),
        Button::press(Text::same("🇪🇸 Español"), "language-es"),
        Button::press(Text::same("🇷🇺 Русский"), "language-ru"),
    ]]
}
