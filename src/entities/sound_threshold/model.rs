use crate::shared::infra::db::Migration;

/// One camera's saved threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundThreshold {
    pub camera: String,
    /// Decibels over the background.
    pub excess_db: f64,
    /// When it was set, in milliseconds since the Unix epoch.
    pub set_at: i64,
    /// Who set it: `web`, `bot`, `local`.
    pub actor: String,
}

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-sound-thresholds",
    statements: &["CREATE TABLE sound_thresholds (
        camera VARCHAR(64) PRIMARY KEY,
        excess_db DOUBLE PRECISION NOT NULL,
        set_at BIGINT NOT NULL,
        actor VARCHAR(16) NOT NULL
    )"],
}];
