use sqlx::Row;

use crate::shared::infra::db::Tx;

/// When the latest intrusion began: the journal's last step from `ARMED` into `ENTRY_DELAY` or `ALARM`. Its
/// alerts, their buttons, and its acknowledgement all name it by this moment.
pub async fn intrusion_start(tx: &mut Tx) -> sqlx::Result<Option<i64>> {
    let row = tx
        .query("SELECT at FROM audit WHERE action = 'intrusion' AND from_mode = 'ARMED' ORDER BY at DESC LIMIT 1")
        .fetch_optional(tx.conn())
        .await?;
    row.map(|row| row.try_get("at")).transpose()
}
