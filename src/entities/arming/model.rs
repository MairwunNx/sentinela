use crate::shared::infra::db::Migration;

/// The guard's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Nobody is guarding: no stream is pulled, nothing is recorded, events only reach the log.
    Disarmed,
    /// The exit delay runs: time to leave.
    Arming,
    Armed,
    /// Someone came in through an entry zone: time to disarm before the alarm.
    EntryDelay,
    Alarm,
}

impl Mode {
    pub const ALL: [Mode; 5] = [Self::Disarmed, Self::Arming, Self::Armed, Self::EntryDelay, Self::Alarm];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disarmed => "DISARMED",
            Self::Arming => "ARMING",
            Self::Armed => "ARMED",
            Self::EntryDelay => "ENTRY_DELAY",
            Self::Alarm => "ALARM",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.as_str() == text)
    }

    /// Whether the streams run and recordings are kept: every mode but `DISARMED`.
    pub fn guards(self) -> bool {
        self != Self::Disarmed
    }
}

/// The guard's state: one row that survives restarts.
#[derive(Debug, Clone, PartialEq)]
pub struct ArmingState {
    pub mode: Mode,
    /// When the mode began, in milliseconds since the Unix epoch.
    pub since: i64,
    /// When `ARMING` or `ENTRY_DELAY` ends.
    pub deadline: Option<i64>,
    /// Notifications stay silent until then.
    pub pause_until: Option<i64>,
    /// What raised `ENTRY_DELAY` or `ALARM`: the camera and the zone.
    pub trigger: Option<String>,
}

impl ArmingState {
    /// The state of a new database: off since `now`.
    pub fn initial(now: i64) -> Self {
        Self { mode: Mode::Disarmed, since: now, deadline: None, pause_until: None, trigger: None }
    }
}

/// The row itself comes at the first start, from the guard's resume.
pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-arming",
    statements: &["CREATE TABLE arming (
        id BIGINT PRIMARY KEY CHECK (id = 1),
        mode VARCHAR(16) NOT NULL,
        since BIGINT NOT NULL,
        deadline BIGINT,
        pause_until BIGINT,
        cause TEXT
    )"],
}];
