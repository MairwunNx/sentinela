use crate::shared::infra::config::TelegramRole;
use crate::shared::infra::db::Migration;

/// What a signed-in person may do in the web app: the role of `telegram.users`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Arms, disarms, pauses, and watches.
    Admin,
    /// Watches, changes nothing.
    Viewer,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Viewer => "viewer",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "admin" => Some(Self::Admin),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }
}

impl From<TelegramRole> for Role {
    fn from(role: TelegramRole) -> Self {
        match role {
            TelegramRole::Admin => Self::Admin,
            TelegramRole::Viewer => Self::Viewer,
        }
    }
}

/// A row of `sessions`.
#[derive(Debug, Clone)]
pub struct Session {
    /// The SHA-256 of the browser's token, in hex.
    pub id: String,
    pub user_id: i64,
    pub username: Option<String>,
    pub role: Role,
    pub created_at: i64,
    pub expires_at: i64,
}

/// The person behind a request, after the session checked out. The API's handlers pass it to their actions.
#[derive(Debug, Clone)]
pub struct SignedIn {
    pub session_id: String,
    pub user_id: i64,
    pub username: Option<String>,
    /// The role `telegram.users` gives now, which may differ from the one at the sign-in.
    pub role: Role,
    pub expires_at: i64,
    /// What the web app sends in `X-CSRF-Token` with each change.
    pub csrf: String,
}

pub const MIGRATIONS: [Migration; 2] = [
    Migration {
        id: "2026-12-20-sessions",
        statements: &["CREATE TABLE sessions (
        id VARCHAR(128) PRIMARY KEY,
        user_id BIGINT NOT NULL,
        role VARCHAR(16) NOT NULL,
        created_at BIGINT NOT NULL,
        expires_at BIGINT NOT NULL
    )"],
    },
    Migration { id: "2026-12-20-sessions-username", statements: &["ALTER TABLE sessions ADD COLUMN username VARCHAR(64)"] },
];
