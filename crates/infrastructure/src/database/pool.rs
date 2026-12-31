use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Debug, thiserror::Error)]
pub enum InfrastructureError {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Database migration error: {0}")]
    Migration(String),
    #[error("Database lock was poisoned")]
    LockPoisoned,
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Error deserializing JSON: {0}")]
    DeserializeError(#[from] serde_json::Error),
    #[error("Timestamp formatting error: {0}")]
    TimeFormat(#[from] time::error::Format),
}

/// A single SQLite connection shared safely between the UI's worker tasks.
/// SQLite serializes writes itself; the mutex prevents concurrent use of one connection.
#[derive(Clone)]
pub struct SqliteRepositoryPool {
    connection: Arc<Mutex<Connection>>,
    pub database_path: PathBuf,
}

impl SqliteRepositoryPool {
    /// Creates a new SQLite repository pool.
    ///
    /// # Errors
    /// Returns an error if the database connection cannot be opened.
    pub fn new<P: AsRef<Path>>(database_url: P) -> Result<Self, InfrastructureError> {
        let mut connection = Connection::open(&database_url)?;
        connection.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA cache_size = -80000;
             PRAGMA temp_store = MEMORY;",
        )?;

        super::migration::migrate(&mut connection)?;

        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
            database_path: database_url.as_ref().to_path_buf(),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, InfrastructureError> {
        self.connection
            .lock()
            .map_err(|_| InfrastructureError::LockPoisoned)
    }

    /// Executes an operation using the shared database connection.
    ///
    /// # Errors
    /// Returns an error if the connection cannot be acquired or the operation fails.
    pub fn execute_db_operation<F, R>(&self, operation: F) -> Result<R, InfrastructureError>
    where
        F: FnOnce(&Connection) -> Result<R, InfrastructureError>,
    {
        let connection = self.lock()?;
        operation(&connection)
    }

    /// Executes an operation inside an immediate SQLite transaction.
    ///
    /// # Errors
    /// Returns an error if the connection cannot be acquired, the operation fails,
    /// or the transaction cannot be committed.
    pub fn execute_in_transaction<F, R>(&self, operation: F) -> Result<R, InfrastructureError>
    where
        F: FnOnce(&Transaction<'_>) -> Result<R, InfrastructureError>,
    {
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = operation(&transaction)?;
        transaction.commit()?;

        drop(connection);

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::OptionalExtension;

    #[test]
    fn applies_initial_schema_to_new_database() {
        let directory = tempfile::tempdir().unwrap();
        let path = &directory.path().join("app.db");
        let pool = SqliteRepositoryPool::new(path).unwrap();

        pool.execute_db_operation(|connection| {
            let table_count: i64 = connection.query_row(
                "SELECT COUNT(*) FROM sqlite_master
                 WHERE type = 'table'
                   AND name IN ('category', 'drive', 'drive_category', 'file', 'settings')",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(table_count, 5);

            let language: Option<String> = connection
                .query_row(
                    "SELECT value FROM settings WHERE key = 'language'",
                    [],
                    |row| row.get(0),
                )
                .optional()?;

            assert_eq!(language, None);
            Ok(())
        })
        .unwrap();

        // Opening the same database again must not reapply the initial migration.
        SqliteRepositoryPool::new(path).unwrap();
    }
}
