use super::super::dal::from_row;
use super::super::model::Calibration;
use crate::shared::infra::db::Tx;

/// The rows of the latest run, one per camera, or none before the first.
pub async fn latest(tx: &mut Tx) -> sqlx::Result<Vec<Calibration>> {
    let rows = tx
        .query(
            "SELECT started_at, camera, minutes, finished_at, windows, background_db, p95_db, p99_db, peak_db, suggested_db, error
            FROM calibrations WHERE started_at = (SELECT MAX(started_at) FROM calibrations) ORDER BY camera",
        )
        .fetch_all(tx.conn())
        .await?;
    rows.iter().map(from_row).collect()
}
