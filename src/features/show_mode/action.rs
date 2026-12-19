use crate::entities::arming::{self, ArmingState};
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;

/// The guard's mode and its delays. Only for those who may know it: the public health check never tells.
pub struct ShowMode {
    db: Db,
}

impl ShowMode {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    pub async fn run(&self) -> Result<ArmingState, AppError> {
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        tx.commit().await?;
        Ok(state)
    }
}
