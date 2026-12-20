use sqlx::Row;
use sqlx::any::AnyRow;

use super::model::Calibration;
use crate::shared::infra::db::Tx;

pub async fn create(tx: &mut Tx, calibration: &Calibration) -> sqlx::Result<()> {
    tx.query(
        "INSERT INTO calibrations (started_at, camera, minutes, finished_at, windows, background_db, p95_db, p99_db, peak_db,
            suggested_db, error) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(calibration.started_at)
    .bind(calibration.camera.clone())
    .bind(i64::from(calibration.minutes))
    .bind(calibration.finished_at)
    .bind(calibration.windows)
    .bind(calibration.background_db)
    .bind(calibration.p95_db)
    .bind(calibration.p99_db)
    .bind(calibration.peak_db)
    .bind(calibration.suggested_db)
    .bind(calibration.error.clone())
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Writes the row of the same run and camera.
pub async fn update(tx: &mut Tx, calibration: &Calibration) -> sqlx::Result<()> {
    tx.query(
        "UPDATE calibrations SET minutes = ?, finished_at = ?, windows = ?, background_db = ?, p95_db = ?, p99_db = ?, peak_db = ?,
            suggested_db = ?, error = ? WHERE started_at = ? AND camera = ?",
    )
    .bind(i64::from(calibration.minutes))
    .bind(calibration.finished_at)
    .bind(calibration.windows)
    .bind(calibration.background_db)
    .bind(calibration.p95_db)
    .bind(calibration.p99_db)
    .bind(calibration.peak_db)
    .bind(calibration.suggested_db)
    .bind(calibration.error.clone())
    .bind(calibration.started_at)
    .bind(calibration.camera.clone())
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub(super) fn from_row(row: &AnyRow) -> sqlx::Result<Calibration> {
    let minutes: i64 = row.try_get("minutes")?;
    Ok(Calibration {
        started_at: row.try_get("started_at")?,
        camera: row.try_get("camera")?,
        minutes: u32::try_from(minutes).unwrap_or(0),
        finished_at: row.try_get("finished_at")?,
        windows: row.try_get("windows")?,
        background_db: row.try_get("background_db")?,
        p95_db: row.try_get("p95_db")?,
        p99_db: row.try_get("p99_db")?,
        peak_db: row.try_get("peak_db")?,
        suggested_db: row.try_get("suggested_db")?,
        error: row.try_get("error")?,
    })
}
