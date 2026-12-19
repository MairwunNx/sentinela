//! What the service remembers about itself between runs: the last version that ran, and whether it stopped cleanly.

use sqlx::Row;

use crate::shared::infra::db::{Migration, Tx};

pub const MIGRATIONS: [Migration; 1] = [Migration {
    id: "2026-12-20-service-state",
    statements: &["CREATE TABLE service_state (name VARCHAR(64) PRIMARY KEY, value TEXT NOT NULL)"],
}];

pub async fn read(tx: &mut Tx, name: &str) -> sqlx::Result<Option<String>> {
    let row = tx.query("SELECT value FROM service_state WHERE name = ?").bind(name.to_owned()).fetch_optional(tx.conn()).await?;
    row.map(|row| row.try_get("value")).transpose()
}

/// Sets the value: a delete and an insert, which every database spells the same.
pub async fn upsert(tx: &mut Tx, name: &str, value: &str) -> sqlx::Result<()> {
    delete(tx, name).await?;
    tx.query("INSERT INTO service_state (name, value) VALUES (?, ?)")
        .bind(name.to_owned())
        .bind(value.to_owned())
        .execute(tx.conn())
        .await?;
    Ok(())
}

pub async fn delete(tx: &mut Tx, name: &str) -> sqlx::Result<()> {
    tx.query("DELETE FROM service_state WHERE name = ?").bind(name.to_owned()).execute(tx.conn()).await?;
    Ok(())
}
