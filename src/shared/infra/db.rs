//! SQLite: one file, one connection behind a mutex (SQLite writes one at a time anyway), migrations forward only.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::Connection;

use crate::shared::lib::time::now_ms;

/// The database. Run a unit of work with [run], which holds the connection for the whole closure.
#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

/// One step of a schema. Never edit or drop one that shipped: add a new one. A release first adds what the next
/// needs (a table, a nullable column) and only a later one removes what nobody reads, so the previous tag still
/// opens the database after a rollback.
pub struct Migration {
    pub id: &'static str,
    pub sql: &'static str,
}

/// What [migrate] did.
pub struct Migrated {
    pub applied: Vec<&'static str>,
    /// Migrations the database has that this build doesn't know: a newer version ran on it.
    pub newer: Vec<String>,
}

impl Db {
    /// Opens or creates the file with WAL, so readers never wait for the writer.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(folder) = path.parent()
            && !folder.as_os_str().is_empty()
        {
            std::fs::create_dir_all(folder).map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        }
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        Ok(Self(Arc::new(Mutex::new(connection))))
    }

    /// Runs `work` in one transaction: all of it lands, or none of it.
    pub fn run<T, E: From<rusqlite::Error>>(&self, work: impl FnOnce(&Connection) -> Result<T, E>) -> Result<T, E> {
        let connection = self.lock();
        let transaction = connection.unchecked_transaction()?;
        let result = work(&transaction)?;
        transaction.commit()?;
        Ok(result)
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Applies the migrations the database lacks, in order, each in its own transaction.
pub fn migrate(db: &Db, migrations: &[&Migration]) -> rusqlite::Result<Migrated> {
    db.run(|connection| {
        connection.execute("CREATE TABLE IF NOT EXISTS migrations (id TEXT PRIMARY KEY, applied_at INTEGER NOT NULL)", [])?;
        Ok::<_, rusqlite::Error>(())
    })?;
    let known: Vec<String> = db.run(|connection| {
        let mut query = connection.prepare("SELECT id FROM migrations ORDER BY applied_at, id")?;
        let ids = query.query_map([], |row| row.get(0))?.collect::<Result<_, _>>()?;
        Ok::<_, rusqlite::Error>(ids)
    })?;
    let mut applied = Vec::new();
    for migration in migrations {
        if known.iter().any(|id| id == migration.id) {
            continue;
        }
        db.run(|connection| {
            connection.execute_batch(migration.sql)?;
            connection.execute("INSERT INTO migrations (id, applied_at) VALUES (?1, ?2)", (migration.id, now_ms()))?;
            Ok::<_, rusqlite::Error>(())
        })?;
        applied.push(migration.id);
    }
    let newer = known.into_iter().filter(|id| !migrations.iter().any(|migration| migration.id == id)).collect();
    Ok(Migrated { applied, newer })
}
