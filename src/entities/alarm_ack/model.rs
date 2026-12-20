use crate::shared::infra::db::Migration;

/// The first acknowledgement of one alarm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlarmAck {
    /// When the alarm began, in milliseconds since the Unix epoch: it names the alarm.
    pub since: i64,
    pub at: i64,
    /// The channel's ID of the person, such as a Telegram user's ID.
    pub user_id: String,
    /// How others read who it was: `@name` or the ID.
    pub name: String,
}

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-alarm-acks",
    statements: &["CREATE TABLE alarm_acks (
            since BIGINT PRIMARY KEY,
            at BIGINT NOT NULL,
            user_id VARCHAR(64) NOT NULL,
            name VARCHAR(64) NOT NULL
        )"],
}];
