use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-19-events",
    sql: "CREATE TABLE events (
        id INTEGER PRIMARY KEY,
        at INTEGER NOT NULL,
        source TEXT NOT NULL,
        camera TEXT,
        zone TEXT,
        kind TEXT NOT NULL,
        confidence REAL NOT NULL
    );
    CREATE INDEX events_at ON events (at);",
}];
