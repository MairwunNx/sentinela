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
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Ru => "ru",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::En),
            "es" => Some(Self::Es),
            "ru" => Some(Self::Ru),
            _ => None,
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

    pub fn get(&self, language: Language) -> &str {
        match language {
            Language::En => &self.en,
            Language::Es => &self.es,
            Language::Ru => &self.ru,
        }
    }
}
