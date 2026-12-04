use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::Connection;

use super::errors::HouseholdResult;

const SCHEMA: &str = include_str!("schema.sql");

#[derive(Clone)]
pub struct Database {
    connection: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &Path) -> HouseholdResult<Database> {
        Database::prepare(Connection::open(path)?)
    }

    pub fn in_memory() -> HouseholdResult<Database> {
        Database::prepare(Connection::open_in_memory()?)
    }

    fn prepare(connection: Connection) -> HouseholdResult<Database> {
        connection.execute_batch(SCHEMA)?;
        Ok(Database {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    pub fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
