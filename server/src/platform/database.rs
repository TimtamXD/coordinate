use std::sync::Arc;

use libsql::{Builder, Connection};
use tokio::sync::{Mutex, MutexGuard};

use super::clock::{Clock, SystemClock};
use super::errors::HouseholdResult;
use super::location::DatabaseLocation;
use super::migrations::bring_up_to_date;
use super::rows::stored_time;

const LOCAL_FILE_SETTINGS: &str =
    "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = OFF; PRAGMA secure_delete = ON;";
const WRITE_THROUGH: &str = "PRAGMA wal_checkpoint(TRUNCATE);";
const CHECK_LINKS: &str = "PRAGMA foreign_keys = ON;";
const IN_MEMORY: &str = ":memory:";

#[derive(Clone)]
pub struct Database {
    connection: Arc<Mutex<Connection>>,
    is_in_the_cloud: bool,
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
        bring_up_to_date(&connection, &stored_time(SystemClock.now())).await?;
        if local_settings.is_some() {
            connection.execute_batch(WRITE_THROUGH).await?;
            connection.execute_batch(CHECK_LINKS).await?;
        }
        Ok(Database {
            connection: Arc::new(Mutex::new(connection)),
            is_in_the_cloud: local_settings.is_none(),
        })
    }

    pub fn is_in_the_cloud(&self) -> bool {
        self.is_in_the_cloud
    }

    pub async fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().await
    }
}
