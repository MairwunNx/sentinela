use crate::shared::infra::db::Migration;

/// A still an incident kept: the picture an alert carried, or the frame around the people of one of its events. It
/// waits on the server's disk under its key until the bucket takes it, and goes when the incident's recordings go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncidentStill {
    pub id: i64,
    pub incident_id: i64,
    pub camera: String,
    /// Milliseconds since the Unix epoch.
    pub taken_at: i64,
    /// The object's key in the bucket, and its path under the upload queue while it waits: `stills/<incident>/…`.
    pub key: String,
    pub bytes: i64,
    pub uploaded_at: Option<i64>,
}

/// A still before the database gave it an ID.
#[derive(Debug, Clone)]
pub struct NewStill {
    pub incident_id: i64,
    pub camera: String,
    pub taken_at: i64,
    pub key: String,
    pub bytes: i64,
}

impl NewStill {
    /// `stills/<incident>/<camera>-<at>.jpg`: one folder an incident, so the bucket's listing reads like the incidents.
    pub fn new(incident_id: i64, camera: &str, taken_at: i64, bytes: i64) -> Self {
        let name: String = camera.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
        Self { incident_id, camera: camera.to_owned(), taken_at, key: format!("stills/{incident_id}/{name}-{taken_at}.jpg"), bytes }
    }
}

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-incident-stills",
    statements: &[
        "CREATE TABLE incident_stills (
            id {id},
            incident_id BIGINT NOT NULL,
            camera VARCHAR(64) NOT NULL,
            taken_at BIGINT NOT NULL,
            object_key VARCHAR(255) NOT NULL,
            bytes BIGINT NOT NULL,
            uploaded_at BIGINT
        )",
        "CREATE INDEX incident_stills_incident_id ON incident_stills (incident_id)",
    ],
}];
