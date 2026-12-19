use crate::entities::session::{self, SignedIn};
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;

/// Ends the session: the token in the browser opens nothing any more.
pub struct SignOut {
    db: Db,
}

impl SignOut {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    pub async fn run(&self, signed_in: &SignedIn) -> Result<(), AppError> {
        let mut tx = self.db.begin().await?;
        session::delete(&mut tx, &signed_in.session_id).await?;
        tx.commit().await?;
        tracing::info!(user_id = signed_in.user_id, "Signed out");
        Ok(())
    }
}
