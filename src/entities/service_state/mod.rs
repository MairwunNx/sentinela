//! What the service remembers about itself between runs: the last version that ran, and whether it stopped cleanly.

use rusqlite::{Connection, OptionalExtension};

use crate::shared::infra::db::Migration;

pub const MIGRATIONS: [Migration; 1] =
    [Migration { id: "2026-12-19-service-state", sql: "CREATE TABLE service_state (key TEXT PRIMARY KEY, value TEXT NOT NULL);" }];

pub fn read(connection: &Connection, key: &str) -> rusqlite::Result<Option<String>> {
    connection.query_row("SELECT value FROM service_state WHERE key = ?1", [key], |row| row.get(0)).optional()
}

pub fn upsert(connection: &Connection, key: &str, value: &str) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO service_state (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        [key, value],
    )?;
    Ok(())
}

pub fn delete(connection: &Connection, key: &str) -> rusqlite::Result<()> {
    connection.execute("DELETE FROM service_state WHERE key = ?1", [key])?;
    Ok(())
}
