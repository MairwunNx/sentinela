use super::db::queries::{self, ClipRow, StillRow};
use crate::entities::incident::Incident;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;

/// The incidents, newest first, a page at a time, each with the clips it sent and the stills it kept.
pub struct ListIncidents {
    db: Db,
}

/// One incident of the page.
pub struct Listed {
    pub incident: Incident,
    pub clips: Vec<ClipRow>,
    pub stills: Vec<StillRow>,
}

const MAX_PAGE: i64 = 100;

impl ListIncidents {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    /// `before`: the `opened_at` of the last one on the previous page, none for the first page.
    pub async fn run(&self, before: Option<i64>, limit: Option<i64>) -> Result<Vec<Listed>, AppError> {
        let limit = limit.unwrap_or(20);
        if !(1..=MAX_PAGE).contains(&limit) {
            return Err(AppError::InvalidInput(format!("limit: 1–{MAX_PAGE}")));
        }
        let mut tx = self.db.begin().await?;
        let incidents = queries::newest(&mut tx, before.unwrap_or(i64::MAX), limit).await?;
        let (mut clips, mut stills) = match (incidents.last(), incidents.first()) {
            (Some(oldest), Some(newest)) => (
                queries::clips(&mut tx, oldest.opened_at, newest.opened_at).await?,
                queries::stills(&mut tx, oldest.opened_at, newest.opened_at).await?,
            ),
            _ => (Vec::new(), Vec::new()),
        };
        tx.commit().await?;
        Ok(incidents
            .into_iter()
            .map(|incident| {
                let (own_clips, rest): (Vec<ClipRow>, Vec<ClipRow>) = clips.drain(..).partition(|clip| clip.incident_id == incident.id);
                clips = rest;
                let (own_stills, rest): (Vec<StillRow>, Vec<StillRow>) =
                    stills.drain(..).partition(|still| still.incident_id == incident.id);
                stills = rest;
                Listed { incident, clips: own_clips, stills: own_stills }
            })
            .collect())
    }
}
