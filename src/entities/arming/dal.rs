use sqlx::Row;

use super::model::{ArmingState, Mode};
use crate::shared::infra::db::Tx;

/// The one row of the guard's state, once [create] has made it.
pub async fn read(tx: &mut Tx) -> sqlx::Result<ArmingState> {
    find(tx).await?.ok_or(sqlx::Error::RowNotFound)
}

/// The row, or none before the first start.
pub async fn find(tx: &mut Tx) -> sqlx::Result<Option<ArmingState>> {
    let row = tx.query("SELECT mode, since, deadline, pause_until, cause FROM arming WHERE id = 1").fetch_optional(tx.conn()).await?;
    row.map(|row| {
        let mode: String = row.try_get("mode")?;
        Ok(ArmingState {
            mode: Mode::parse(&mode).unwrap_or(Mode::Disarmed),
            since: row.try_get("since")?,
            deadline: row.try_get("deadline")?,
            pause_until: row.try_get("pause_until")?,
            trigger: row.try_get("cause")?,
        })
    })
    .transpose()
}

pub async fn create(tx: &mut Tx, state: &ArmingState) -> sqlx::Result<()> {
    tx.query("INSERT INTO arming (id, mode, since, deadline, pause_until, cause) VALUES (1, ?, ?, ?, ?, ?)")
        .bind(state.mode.as_str())
        .bind(state.since)
        .bind(state.deadline)
        .bind(state.pause_until)
        .bind(state.trigger.clone())
        .execute(tx.conn())
        .await?;
    Ok(())
}

pub async fn update(tx: &mut Tx, state: &ArmingState) -> sqlx::Result<()> {
    tx.query("UPDATE arming SET mode = ?, since = ?, deadline = ?, pause_until = ?, cause = ? WHERE id = 1")
        .bind(state.mode.as_str())
        .bind(state.since)
        .bind(state.deadline)
        .bind(state.pause_until)
        .bind(state.trigger.clone())
        .execute(tx.conn())
        .await?;
    Ok(())
}
