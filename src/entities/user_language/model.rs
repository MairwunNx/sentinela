use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-user-languages",
    statements: &["CREATE TABLE user_languages (
        user_id BIGINT PRIMARY KEY,
        language VARCHAR(8) NOT NULL,
        set_at BIGINT NOT NULL
    )"],
}];
