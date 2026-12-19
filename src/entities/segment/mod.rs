//! Recorded segments and their chain of hashes (TASK-9). The schema comes now, the DAL with the recorder.

use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-segments",
    statements: &[
        "CREATE TABLE segments (
            id {id},
            camera VARCHAR(64) NOT NULL,
            stream VARCHAR(16) NOT NULL,
            path VARCHAR(512) NOT NULL UNIQUE,
            started_at BIGINT NOT NULL,
            duration_ms BIGINT NOT NULL,
            bytes BIGINT NOT NULL,
            sha256 VARCHAR(64) NOT NULL,
            prev_sha256 VARCHAR(64),
            incident_id BIGINT,
            pinned_until BIGINT,
            FOREIGN KEY (incident_id) REFERENCES incidents (id)
        )",
        "CREATE INDEX segments_camera_started_at ON segments (camera, started_at)",
    ],
}];
