use super::db::queries::{self, IncidentRow};
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;

/// The incidents, newest first, a page at a time. Incidents come from TASK-13: until then the list is empty.
pub struct ListIncidents {
    db: Db,
}

const MAX_PAGE: i64 = 100;

impl ListIncidents {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    /// `before`: the `opened_at` of the last one on the previous page, none for the first page.
    pub async fn run(&self, before: Option<i64>, limit: Option<i64>) -> Result<Vec<IncidentRow>, AppError> {
        let limit = limit.unwrap_or(20);
        if !(1..=MAX_PAGE).contains(&limit) {
            return Err(AppError::InvalidInput(format!("limit: 1–{MAX_PAGE}")));
        }
        let mut tx = self.db.begin().await?;
        let rows = queries::newest(&mut tx, before.unwrap_or(i64::MAX), limit).await?;
        tx.commit().await?;
        Ok(rows)
    }
}
