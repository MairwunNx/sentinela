use rusqlite::Connection;

use super::model::ArmingState;

/// The one row of the guard's state.
pub fn read(connection: &Connection) -> rusqlite::Result<ArmingState> {
    connection.query_row("SELECT mode, since, deadline, pause_until, trigger FROM arming WHERE id = 1", [], ArmingState::from_row)
}

pub fn update(connection: &Connection, state: &ArmingState) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE arming SET mode = ?1, since = ?2, deadline = ?3, pause_until = ?4, trigger = ?5 WHERE id = 1",
        (state.mode.as_str(), state.since, state.deadline, state.pause_until, &state.trigger),
    )?;
    Ok(())
}
