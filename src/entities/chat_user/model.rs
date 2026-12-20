use crate::shared::infra::db::Migration;

/// One person on one channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatUser {
    /// `telegram`.
    pub channel: String,
    /// The channel's ID of the person, such as a Telegram user's ID.
    pub user_id: String,
    /// Their username when they last wrote.
    pub username: Option<String>,
    /// The username of `telegram.users` this ID stands for, in lower case: bound at the first word, kept when the
    /// username changes.
    pub listed_as: Option<String>,
    pub first_seen: i64,
    pub last_seen: i64,
}

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-chat-users",
    statements: &[
        "CREATE TABLE chat_users (
            channel VARCHAR(16) NOT NULL,
            user_id VARCHAR(64) NOT NULL,
            username VARCHAR(64),
            listed_as VARCHAR(64),
            first_seen BIGINT NOT NULL,
            last_seen BIGINT NOT NULL,
            PRIMARY KEY (channel, user_id)
        )",
        "CREATE UNIQUE INDEX chat_users_listed_as ON chat_users (channel, listed_as)",
    ],
}];
