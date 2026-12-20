use crate::shared::infra::db::Migration;

/// One camera in one run.
#[derive(Debug, Clone, PartialEq)]
pub struct Calibration {
    /// When the run started, in milliseconds since the Unix epoch: the rows of one run share it.
    pub started_at: i64,
    pub camera: String,
    pub minutes: u32,
    /// None while it listens.
    pub finished_at: Option<i64>,
    /// Windows of 100 ms it heard.
    pub windows: i64,
    /// The median level, in dBFS: the background.
    pub background_db: Option<f64>,
    pub p95_db: Option<f64>,
    pub p99_db: Option<f64>,
    /// The loudest window.
    pub peak_db: Option<f64>,
    /// The threshold it suggests, in decibels over the background.
    pub suggested_db: Option<f64>,
    /// Why it heard nothing, such as a camera out of reach.
    pub error: Option<String>,
}

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-calibrations",
    statements: &["CREATE TABLE calibrations (
            started_at BIGINT NOT NULL,
            camera VARCHAR(64) NOT NULL,
            minutes INTEGER NOT NULL,
            finished_at BIGINT,
            windows BIGINT NOT NULL,
            background_db DOUBLE PRECISION,
            p95_db DOUBLE PRECISION,
            p99_db DOUBLE PRECISION,
            peak_db DOUBLE PRECISION,
            suggested_db DOUBLE PRECISION,
            error TEXT,
            PRIMARY KEY (started_at, camera)
        )"],
}];
