use super::super::model::Calibration;

/// A run whose rows stay open this long after its end was cut short by a restart: it no longer runs.
const GRACE_MS: i64 = 120_000;

/// When the run among `rows` that still listens ends, if one does.
pub fn running_until(rows: &[Calibration], now: i64) -> Option<i64> {
    rows.iter()
        .filter(|row| row.finished_at.is_none())
        .map(|row| row.started_at + i64::from(row.minutes) * 60_000)
        .find(|&ends| now < ends + GRACE_MS)
}
