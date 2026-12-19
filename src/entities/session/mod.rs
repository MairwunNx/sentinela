//! Sign-in sessions of the web app (TASK-15). The schema comes now, the DAL with the sign-in.

use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-sessions",
    statements: &["CREATE TABLE sessions (
        id VARCHAR(128) PRIMARY KEY,
        user_id BIGINT NOT NULL,
        role VARCHAR(16) NOT NULL,
        created_at BIGINT NOT NULL,
        expires_at BIGINT NOT NULL
    )"],
}];
