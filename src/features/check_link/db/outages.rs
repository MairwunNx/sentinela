use sqlx::Row;

use crate::entities::link::{OUTAGE_PREFIX, Outage, Target};
use crate::shared::infra::db::Tx;

/// The outages the last run left in `service_state`.
pub async fn list(tx: &mut Tx) -> sqlx::Result<Vec<Outage>> {
    let rows =
        tx.query("SELECT name, value FROM service_state WHERE name LIKE ?").bind(format!("{OUTAGE_PREFIX}%")).fetch_all(tx.conn()).await?;
    let mut outages = Vec::new();
    for row in rows {
        let name: String = row.try_get("name")?;
        let value: String = row.try_get("value")?;
        let target = name.strip_prefix(OUTAGE_PREFIX).and_then(Target::parse);
        if let Some(outage) = target.and_then(|target| Outage::parse(target, &value)) {
            outages.push(outage);
        }
    }
    Ok(outages)
}
