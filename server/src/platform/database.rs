use std::sync::Arc;

use libsql::{Builder, Connection};
use tokio::sync::{Mutex, MutexGuard};

use super::errors::HouseholdResult;
use super::location::DatabaseLocation;

const SCHEMA: &str = include_str!("schema.sql");
const LOCAL_FILE_SETTINGS: &str = "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;";
const IN_MEMORY: &str = ":memory:";

#[derive(Clone)]
pub struct Database {
    connection: Arc<Mutex<Connection>>,
}

impl Database {
    pub async fn open(location: &DatabaseLocation) -> HouseholdResult<Database> {
        match location {
            DatabaseLocation::LocalFile(path) => {
                let file = Builder::new_local(path).build().await?;
                Database::prepare(file.connect()?, Some(LOCAL_FILE_SETTINGS)).await
            }
            DatabaseLocation::Turso { address, token } => {
                let cloud = Builder::new_remote(address.clone(), token.clone())
                    .build()
                    .await?;
                Database::prepare(cloud.connect()?, None).await
            }
        }
    }

    pub async fn in_memory() -> HouseholdResult<Database> {
        let memory = Builder::new_local(IN_MEMORY).build().await?;
        Database::prepare(memory.connect()?, Some(LOCAL_FILE_SETTINGS)).await
    }

    async fn prepare(
        connection: Connection,
        local_settings: Option<&str>,
    ) -> HouseholdResult<Database> {
        if let Some(settings) = local_settings {
            connection.execute_batch(settings).await?;
        }
        connection.execute_batch(SCHEMA).await?;
        Ok(Database {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    pub async fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().await
    }
}
