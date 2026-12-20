use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 3] = [
    Migration {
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
    },
    // Nullable, so the previous release still writes its rows after a rollback.
    Migration {
        id: "2026-12-20-events-severity",
        statements: &["ALTER TABLE events ADD COLUMN severity VARCHAR(16)", "ALTER TABLE events ADD COLUMN detail TEXT"],
    },
    // The incident an event belongs to, none for an event no incident took.
    Migration { id: "2026-12-20-events-incident", statements: &["ALTER TABLE events ADD COLUMN incident_id BIGINT"] },
];
