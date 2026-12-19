//! Incidents: what the core links events into (TASK-13). The schema comes now, so the first release that fills
//! it needs no migration of the core's tables.

use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-incidents",
    statements: &[
        "CREATE TABLE incidents (
            id {id},
            opened_at BIGINT NOT NULL,
            closed_at BIGINT,
            severity VARCHAR(16) NOT NULL,
            status VARCHAR(16) NOT NULL,
            summary TEXT
        )",
        "CREATE INDEX incidents_opened_at ON incidents (opened_at)",
    ],
}];
