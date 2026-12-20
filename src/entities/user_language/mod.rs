//! The language each person chose for the web app. A person without a row reads the language of their
//! `telegram.users` entry, or `notify.language`.

mod dal;
mod model;

pub use dal::{put, read};
pub use model::MIGRATIONS;
