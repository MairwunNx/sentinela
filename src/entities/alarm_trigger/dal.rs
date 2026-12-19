use sqlx::Row;

use crate::shared::infra::db::Tx;
use crate::shared::infra::events::EventKind;

/// Every saved kind. Kinds this build doesn't know are skipped.
pub async fn list(tx: &mut Tx) -> sqlx::Result<Vec<EventKind>> {
    let rows = tx.query("SELECT kind FROM alarm_triggers ORDER BY kind").fetch_all(tx.conn()).await?;
    rows.iter()
        .map(|row| row.try_get::<String, _>("kind"))
        .map(|kind| kind.map(|kind| EventKind::parse(&kind)))
        .filter_map(Result::transpose)
        .collect()
}

/// Saves the set in place of the old one. An empty one clears the table.
pub async fn replace(tx: &mut Tx, kinds: &[EventKind]) -> sqlx::Result<()> {
    tx.query("DELETE FROM alarm_triggers").execute(tx.conn()).await?;
    for kind in kinds {
        tx.query("INSERT INTO alarm_triggers (kind) VALUES (?)").bind(kind.as_str()).execute(tx.conn()).await?;
    }
    Ok(())
}
