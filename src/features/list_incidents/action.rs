use super::db::queries::{self, ClipRow};
use crate::entities::incident::Incident;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;

/// The incidents, newest first, a page at a time, each with the clips it sent.
pub struct ListIncidents {
    db: Db,
}

const MAX_PAGE: i64 = 100;

impl ListIncidents {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    /// `before`: the `opened_at` of the last one on the previous page, none for the first page.
    pub async fn run(&self, before: Option<i64>, limit: Option<i64>) -> Result<Vec<(Incident, Vec<ClipRow>)>, AppError> {
        let limit = limit.unwrap_or(20);
        if !(1..=MAX_PAGE).contains(&limit) {
            return Err(AppError::InvalidInput(format!("limit: 1–{MAX_PAGE}")));
        }
        let mut tx = self.db.begin().await?;
        let incidents = queries::newest(&mut tx, before.unwrap_or(i64::MAX), limit).await?;
        let mut clips = match (incidents.last(), incidents.first()) {
            (Some(oldest), Some(newest)) => queries::clips(&mut tx, oldest.opened_at, newest.opened_at).await?,
            _ => Vec::new(),
        };
        tx.commit().await?;
        Ok(incidents
            .into_iter()
            .map(|incident| {
                let (own, rest): (Vec<ClipRow>, Vec<ClipRow>) = clips.drain(..).partition(|clip| clip.incident_id == incident.id);
                clips = rest;
                (incident, own)
            })
            .collect())
    }
}
