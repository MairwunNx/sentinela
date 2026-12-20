use crate::shared::infra::db::Migration;

/// Who asked for a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    /// A command or a button from a two-way channel, such as Telegram.
    Bot,
    /// A signed-in person in the web app.
    Web,
    /// The service itself: a delay ended, a detector saw someone.
    System,
    /// A request from the machine itself, through `/local/…`.
    Local,
}

impl Actor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bot => "bot",
            Self::Web => "web",
            Self::System => "system",
            Self::Local => "local",
        }
    }
}

/// One line of the journal: what changed, who changed it, and when.
#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub at: i64,
    pub actor: Actor,
    /// `arm`, `disarm`, `pause`, `resume`, `triggers`, `calibrate`, `sound-thresholds`, `exit-delay-over`, `intrusion`, `entry-delay-over`, `start`, `stop`.
    pub action: &'static str,
    pub from_mode: Option<&'static str>,
    pub to_mode: Option<&'static str>,
    pub detail: Option<String>,
}

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-audit",
    statements: &[
        "CREATE TABLE audit (
            id {id},
            at BIGINT NOT NULL,
            actor VARCHAR(16) NOT NULL,
            action VARCHAR(32) NOT NULL,
            from_mode VARCHAR(16),
            to_mode VARCHAR(16),
            detail TEXT
        )",
        "CREATE INDEX audit_at ON audit (at)",
    ],
}];
