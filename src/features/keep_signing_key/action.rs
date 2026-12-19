use crate::entities::service_state;
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::sign::random_key;

/// The key that signs the buttons and links of notifications. The first start makes one and the database keeps it,
/// so a button sent before a restart or an update still works after it.
pub struct KeepSigningKey {
    db: Db,
}

const NAME: &str = "signing_key";

impl KeepSigningKey {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    pub async fn run(&self) -> Result<String, AppError> {
        let mut tx = self.db.begin().await?;
        let key = match service_state::read(&mut tx, NAME).await? {
            Some(key) if !key.is_empty() => key,
            _ => {
                let key = random_key();
                service_state::upsert(&mut tx, NAME, &key).await?;
                tracing::info!("A new key signs the notifications' buttons");
                key
            }
        };
        tx.commit().await?;
        Ok(key)
    }
}
