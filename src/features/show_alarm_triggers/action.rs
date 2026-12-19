use crate::entities::alarm_trigger::{self, Triggers};
use crate::shared::infra::db::Db;
use crate::shared::infra::events::EventKind;
use crate::shared::lib::errors::AppError;

/// The events that raise the alarm now, and whether someone chose them or they come from the config.
pub struct ShowAlarmTriggers {
    db: Db,
    defaults: Vec<EventKind>,
}

impl ShowAlarmTriggers {
    pub fn new(db: Db, defaults: Vec<EventKind>) -> Self {
        Self { db, defaults }
    }

    pub async fn run(&self) -> Result<Triggers, AppError> {
        let mut tx = self.db.begin().await?;
        let saved = alarm_trigger::list(&mut tx).await?;
        tx.commit().await?;
        Ok(alarm_trigger::effective(saved, &self.defaults))
    }
}
