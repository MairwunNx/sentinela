//! The language each person chose, in the web app or with the bot's `/language`: one choice per Telegram ID for the
//! web app, the bot's answers, and the alerts. A person without a row reads the language of their `telegram.users`
//! entry, or `notify.language`.

mod dal;
mod model;

pub use dal::{put, read};
pub use model::MIGRATIONS;
