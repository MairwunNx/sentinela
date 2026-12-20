use crate::shared::infra::db::Migration;

/// What opened an incident.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A sound while nothing moved yet: a warning with a clip, unless someone moves after it.
    Sound,
    /// The guard's entry delay or alarm.
    Intrusion,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sound => "sound",
            Self::Intrusion => "intrusion",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Sound, Self::Intrusion].into_iter().find(|kind| kind.as_str() == text)
    }
}

/// Events of one window, linked: a person who walks past both cameras is one incident, not two.
#[derive(Debug, Clone, PartialEq)]
pub struct Incident {
    pub id: i64,
    pub kind: Kind,
    /// Milliseconds since the Unix epoch.
    pub opened_at: i64,
    /// The latest event in it: the window runs from here.
    pub last_at: i64,
    pub closed_at: Option<i64>,
    /// `info`, `warning`, or `critical`: the most severe it reached.
    pub severity: String,
    /// `open` or `closed`.
    pub status: String,
    /// What happened, in a line: the cameras and the kinds of event, in order.
    pub summary: Option<String>,
    /// The cameras that saw something, in the order they did.
    pub cameras: Vec<String>,
    /// The first sound, and the camera that heard it.
    pub sound_at: Option<i64>,
    pub sound_camera: Option<String>,
    /// When the guard's intrusion began: the key of its alerts and their buttons.
    pub intrusion_at: Option<i64>,
    /// When the warning of a sound alone went out.
    pub warned_at: Option<i64>,
    /// When the clips went out.
    pub clips_at: Option<i64>,
    pub acked_at: Option<i64>,
    pub acked_by: Option<String>,
    pub disarmed_at: Option<i64>,
    pub disarmed_by: Option<String>,
}

pub const MIGRATIONS: [Migration; 2] = [
    Migration {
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
    },
    // Nullable, so the previous release still reads the table after a rollback.
    Migration {
        id: "2026-12-20-incidents-detail",
        statements: &[
            "ALTER TABLE incidents ADD COLUMN kind VARCHAR(16)",
            "ALTER TABLE incidents ADD COLUMN last_at BIGINT",
            "ALTER TABLE incidents ADD COLUMN cameras TEXT",
            "ALTER TABLE incidents ADD COLUMN sound_at BIGINT",
            "ALTER TABLE incidents ADD COLUMN sound_camera VARCHAR(64)",
            "ALTER TABLE incidents ADD COLUMN intrusion_at BIGINT",
            "ALTER TABLE incidents ADD COLUMN warned_at BIGINT",
            "ALTER TABLE incidents ADD COLUMN clips_at BIGINT",
            "ALTER TABLE incidents ADD COLUMN acked_at BIGINT",
            "ALTER TABLE incidents ADD COLUMN acked_by VARCHAR(64)",
            "ALTER TABLE incidents ADD COLUMN disarmed_at BIGINT",
            "ALTER TABLE incidents ADD COLUMN disarmed_by VARCHAR(64)",
            "CREATE INDEX incidents_closed_at ON incidents (closed_at)",
        ],
    },
];
