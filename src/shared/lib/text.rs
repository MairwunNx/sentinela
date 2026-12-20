//! Texts in every language the service speaks. A notification, a command's answer, and an action's refusal carry
//! all of them, and each reader gets their own.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The languages the service speaks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// English.
    #[default]
    En,
    /// Spanish.
    Es,
    /// Russian.
    Ru,
}

impl Language {
    pub const ALL: [Language; 3] = [Self::En, Self::Es, Self::Ru];

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.as_str() == text)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Ru => "ru",
        }
    }
}

/// One text in every language the service speaks: each recipient reads it in their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub en: String,
    pub es: String,
    pub ru: String,
}

impl Text {
    pub fn new(en: impl Into<String>, es: impl Into<String>, ru: impl Into<String>) -> Self {
        Self { en: en.into(), es: es.into(), ru: ru.into() }
    }

    /// The same words in every language, such as a camera's name.
    pub fn same(text: impl Into<String>) -> Self {
        let text = text.into();
        Self { en: text.clone(), es: text.clone(), ru: text }
    }

    /// Joins texts language by language.
    pub fn join(texts: &[Text], separator: &str) -> Self {
        let each = |pick: fn(&Text) -> &String| texts.iter().map(pick).cloned().collect::<Vec<_>>().join(separator);
        Self { en: each(|text| &text.en), es: each(|text| &text.es), ru: each(|text| &text.ru) }
    }

    pub fn get(&self, language: Language) -> &str {
        match language {
            Language::En => &self.en,
            Language::Es => &self.es,
            Language::Ru => &self.ru,
        }
    }
}
