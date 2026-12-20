use sqlx::Row;

use crate::shared::infra::db::Tx;

/// The hash of the camera's newest segment, for the next one to chain to.
pub async fn last_sha256(tx: &mut Tx, camera: &str) -> sqlx::Result<Option<String>> {
    let row = tx
        .query("SELECT sha256 FROM segments WHERE camera = ? ORDER BY id DESC LIMIT 1")
        .bind(camera.to_owned())
        .fetch_optional(tx.conn())
        .await?;
    row.map(|row| row.try_get("sha256")).transpose()
}
