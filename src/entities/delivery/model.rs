use crate::shared::infra::db::Migration;

/// How a delivery ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// A new message.
    Sent,
    /// The first message of the incident, rewritten.
    Updated,
    /// The first message of the incident, rewritten for the last time.
    Closed,
    /// Every attempt failed.
    Failed,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sent => "sent",
            Self::Updated => "updated",
            Self::Closed => "closed",
            Self::Failed => "failed",
        }
    }
}

/// One notification on one channel to one recipient: what became of it, and the channel's ID of the message, so a
/// later notification of the same incident can rewrite or close it.
#[derive(Debug, Clone)]
pub struct Delivery {
    pub at: i64,
    pub incident: Option<String>,
    /// `telegram`, `webhook:<name>`.
    pub channel: String,
    pub recipient: String,
    pub severity: &'static str,
    pub status: Status,
    pub message_id: Option<String>,
    pub attempts: u32,
    pub error: Option<String>,
}

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-deliveries",
    statements: &[
        "CREATE TABLE deliveries (
            id {id},
            at BIGINT NOT NULL,
            incident VARCHAR(64),
            channel VARCHAR(64) NOT NULL,
            recipient VARCHAR(64) NOT NULL,
            severity VARCHAR(16) NOT NULL,
            status VARCHAR(16) NOT NULL,
            message_id VARCHAR(64),
            attempts BIGINT NOT NULL,
            error TEXT
        )",
        "CREATE INDEX deliveries_incident ON deliveries (incident, channel, recipient)",
    ],
}];
