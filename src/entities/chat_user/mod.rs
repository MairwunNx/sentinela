//! The people who wrote to a two-way channel such as the Telegram bot: the ID behind a username of
//! `telegram.users`, and whether they ever wrote, without which the bot can't write to them. The language each one
//! chose lives in `user_language`, shared with the web app.

mod dal;
mod model;

pub use dal::{create, read, read_listed, update};
pub use model::{ChatUser, MIGRATIONS};
