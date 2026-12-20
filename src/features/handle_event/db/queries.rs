use sqlx::Row;

use crate::shared::infra::db::Tx;

/// How many events of the given kinds came since `since`: the triggers of one intrusion.
pub async fn count_since(tx: &mut Tx, since: i64, kinds: &[&str]) -> sqlx::Result<i64> {
    let rows = tx.query("SELECT kind, COUNT(*) AS n FROM events WHERE at >= ? GROUP BY kind").bind(since).fetch_all(tx.conn()).await?;
    let mut count = 0;
    for row in rows {
        let kind: String = row.try_get("kind")?;
        if kinds.contains(&kind.as_str()) {
            count += row.try_get::<i64, _>("n")?;
        }
    }
    Ok(count)
}
