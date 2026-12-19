use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-events",
    statements: &[
        "CREATE TABLE events (
            id {id},
            at BIGINT NOT NULL,
            source VARCHAR(64) NOT NULL,
            camera VARCHAR(64),
            zone VARCHAR(64),
            kind VARCHAR(16) NOT NULL,
            confidence DOUBLE PRECISION NOT NULL
        )",
        "CREATE INDEX events_at ON events (at)",
    ],
}];
