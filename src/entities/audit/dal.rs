use rusqlite::Connection;

use super::model::AuditEntry;

pub fn create(connection: &Connection, entry: &AuditEntry) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO audit (at, actor, action, from_mode, to_mode, detail) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (entry.at, entry.actor.as_str(), entry.action, entry.from_mode, entry.to_mode, &entry.detail),
    )?;
    Ok(())
}
