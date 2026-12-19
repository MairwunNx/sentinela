//! Recorded segments and their chain of hashes (TASK-9). The schema comes now, the DAL with the recorder.

use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-19-segments",
    sql: "CREATE TABLE segments (
        id INTEGER PRIMARY KEY,
        camera TEXT NOT NULL,
        stream TEXT NOT NULL,
        path TEXT NOT NULL UNIQUE,
        started_at INTEGER NOT NULL,
        duration_ms INTEGER NOT NULL,
        bytes INTEGER NOT NULL,
        sha256 TEXT NOT NULL,
        prev_sha256 TEXT,
        incident_id INTEGER REFERENCES incidents (id),
        pinned_until INTEGER
    );
    CREATE INDEX segments_camera_started_at ON segments (camera, started_at);",
}];
