use crate::shared::infra::db::Migration;

/// Which of a camera's streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    /// Full resolution: kept only in the ring buffer, unless an incident pins it.
    Main,
    /// The substream: kept as long as the budget allows.
    Sub,
}

impl Stream {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Sub => "sub",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "main" => Some(Self::Main),
            "sub" => Some(Self::Sub),
            _ => None,
        }
    }
}

/// A row of `segments`. `prev_sha256`, the hash of the camera's segment before this one, and `incident_id` stay in
/// the table: the evidence package (TASK-19) and the incidents (TASK-13) read them.
#[derive(Debug, Clone)]
pub struct Segment {
    pub id: i64,
    pub camera: String,
    pub stream: Stream,
    /// The key in the bucket, and the file's path under the upload queue while it waits.
    pub path: String,
    /// The key of the stream's init, which has to come in front of the segment.
    pub init_path: Option<String>,
    /// Milliseconds since the Unix epoch.
    pub started_at: i64,
    pub duration_ms: i64,
    pub bytes: i64,
    /// The SHA-256 of the segment's bytes, in hex.
    pub sha256: String,
    /// An incident holds the segment until then.
    pub pinned_until: Option<i64>,
    /// None while the segment waits in the upload queue.
    pub uploaded_at: Option<i64>,
}

/// A segment to add.
#[derive(Debug, Clone)]
pub struct NewSegment {
    pub camera: String,
    pub stream: Stream,
    pub path: String,
    pub init_path: String,
    pub started_at: i64,
    pub duration_ms: i64,
    pub bytes: i64,
    pub sha256: String,
    pub prev_sha256: Option<String>,
}

pub const MIGRATIONS: [Migration; 2] = [
    Migration {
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
    },
    Migration {
        id: "2026-12-20-segments-upload",
        statements: &[
            "ALTER TABLE segments ADD COLUMN init_path VARCHAR(512)",
            "ALTER TABLE segments ADD COLUMN uploaded_at BIGINT",
            "CREATE INDEX segments_uploaded_at ON segments (uploaded_at, started_at)",
        ],
    },
];
