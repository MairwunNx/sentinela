//! Incidents: what the core links events into (TASK-13). The schema comes now, so the first release that fills
//! it needs no migration of the core's tables.

use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-19-incidents",
    sql: "CREATE TABLE incidents (
        id INTEGER PRIMARY KEY,
        opened_at INTEGER NOT NULL,
        closed_at INTEGER,
        severity TEXT NOT NULL,
        status TEXT NOT NULL,
        summary TEXT
    );
    CREATE INDEX incidents_opened_at ON incidents (opened_at);",
}];
