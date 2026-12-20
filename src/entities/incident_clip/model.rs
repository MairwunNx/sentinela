use crate::shared::infra::db::Migration;

/// A clip an incident sent: a span of one camera's recording, which the incident's pin keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncidentClip {
    pub incident_id: i64,
    pub camera: String,
    /// `main` or `sub`.
    pub stream: String,
    /// Milliseconds since the Unix epoch.
    pub from_at: i64,
    pub to_at: i64,
    pub bytes: i64,
}

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-incident-clips",
    statements: &[
        "CREATE TABLE incident_clips (
            id {id},
            incident_id BIGINT NOT NULL,
            camera VARCHAR(64) NOT NULL,
            stream VARCHAR(16) NOT NULL,
            from_at BIGINT NOT NULL,
            to_at BIGINT NOT NULL,
            bytes BIGINT NOT NULL
        )",
        "CREATE INDEX incident_clips_incident_id ON incident_clips (incident_id)",
    ],
}];
