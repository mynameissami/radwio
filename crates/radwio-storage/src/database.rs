use rusqlite::Connection;
use std::path::Path;
use thiserror::Error;

use crate::migrations::run_migrations;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Experiment not found: {0}")]
    NotFound(String),
    #[error("Migration error: {0}")]
    Migration(String),
}

pub struct DatabaseManager {
    conn: Connection,
}

impl DatabaseManager {
    /// Opens or creates a database at the specified file path.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        let mut manager = Self { conn };
        manager.init()?;
        Ok(manager)
    }

    /// Opens an in-memory database for testing and transient sessions.
    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        let mut manager = Self { conn };
        manager.init()?;
        Ok(manager)
    }

    fn init(&mut self) -> Result<(), StorageError> {
        self.conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;",
        )?;
        run_migrations(&mut self.conn)?;
        Ok(())
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    pub fn connection_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }
}
