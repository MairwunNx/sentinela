use rusqlite::Connection;

use crate::shared::infra::events::Event;

pub fn create(connection: &Connection, event: &Event) -> rusqlite::Result<i64> {
    connection.execute(
        "INSERT INTO events (at, source, camera, zone, kind, confidence) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (event.at, &event.source, &event.camera, &event.zone, event.kind.as_str(), f64::from(event.confidence)),
    )?;
    Ok(connection.last_insert_rowid())
}
