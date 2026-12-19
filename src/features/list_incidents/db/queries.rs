use sqlx::Row;

use crate::shared::infra::db::Tx;

/// One incident as the list shows it.
pub struct IncidentRow {
    pub id: i64,
    pub opened_at: i64,
    pub closed_at: Option<i64>,
    pub severity: String,
    pub status: String,
    pub summary: Option<String>,
}

/// The newest incidents first, opened before `before`, at most `limit`.
pub async fn newest(tx: &mut Tx, before: i64, limit: i64) -> sqlx::Result<Vec<IncidentRow>> {
    let rows = tx
        .query(
            "SELECT id, opened_at, closed_at, severity, status, summary FROM incidents WHERE opened_at < ? ORDER BY opened_at DESC, id DESC LIMIT ?",
        )
        .bind(before)
        .bind(limit)
        .fetch_all(tx.conn())
        .await?;
    rows.into_iter()
        .map(|row| {
            Ok(IncidentRow {
                id: row.try_get("id")?,
                opened_at: row.try_get("opened_at")?,
                closed_at: row.try_get("closed_at")?,
                severity: row.try_get("severity")?,
                status: row.try_get("status")?,
                summary: row.try_get("summary")?,
            })
        })
        .collect()
}
