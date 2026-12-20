use sqlx::Row;

use crate::shared::infra::db::Tx;

/// How far before the intrusion's start its opening event may lie: a detector stamps the moment it saw the frame,
/// which comes before the guard reacts.
const OPENER_LEAD_MS: i64 = 60_000;

/// How many events of the given kinds belong to the intrusion that began at `since`: the one that opened it, the
/// latest of those kinds up to `since`, and every one after.
pub async fn count_since(tx: &mut Tx, since: i64, kinds: &[&str]) -> sqlx::Result<i64> {
    let rows = tx.query("SELECT kind, at FROM events WHERE at >= ? ORDER BY at").bind(since - OPENER_LEAD_MS).fetch_all(tx.conn()).await?;
    let mut opener = false;
    let mut count = 0;
    for row in rows {
        let kind: String = row.try_get("kind")?;
        if !kinds.contains(&kind.as_str()) {
            continue;
        }
        let at: i64 = row.try_get("at")?;
        if at < since {
            opener = true;
        } else {
            count += 1;
        }
    }
    Ok(count + i64::from(opener))
}
