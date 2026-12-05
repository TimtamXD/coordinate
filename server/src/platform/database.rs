use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use libsql::{Builder, Connection};
use tokio::sync::{Mutex, MutexGuard};

use super::clock::{Clock, SystemClock};
use super::errors::HouseholdResult;
use super::location::DatabaseLocation;
use super::migrations::bring_up_to_date;
use super::rows::stored_time;

const LOCAL_FILE_SETTINGS: &str = "PRAGMA journal_mode = WAL; PRAGMA secure_delete = ON;";
const WRITE_THROUGH: &str = "PRAGMA wal_checkpoint(TRUNCATE);";
const CHECK_LINKS: &str = "PRAGMA foreign_keys = ON;";
const UPGRADE_WITHOUT_CHECKING_LINKS: &str = "PRAGMA foreign_keys = OFF;";
const IN_MEMORY: &str = ":memory:";
const CLOUD_CONNECTIONS: usize = 6;

#[derive(Clone)]
pub struct Database {
    connections: Arc<Vec<Mutex<Connection>>>,
    next_to_wait_for: Arc<AtomicUsize>,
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
                let connections = (0..CLOUD_CONNECTIONS)
                    .map(|_| cloud.connect())
                    .collect::<Result<Vec<_>, _>>()?;
                Database::prepare_all(connections, None).await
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
        Database::prepare_all(vec![connection], local_settings).await
    }

    async fn prepare_all(
        connections: Vec<Connection>,
        local_settings: Option<&str>,
    ) -> HouseholdResult<Database> {
        let connection = &connections[0];
        if let Some(settings) = local_settings {
            connection.execute_batch(settings).await?;
        }
        connection
            .execute_batch(UPGRADE_WITHOUT_CHECKING_LINKS)
            .await?;
        bring_up_to_date(connection, &stored_time(SystemClock.now())).await?;
        if local_settings.is_some() {
            connection.execute_batch(WRITE_THROUGH).await?;
        }
        connection.execute_batch(CHECK_LINKS).await?;
        Ok(Database {
            connections: Arc::new(connections.into_iter().map(Mutex::new).collect()),
            next_to_wait_for: Arc::default(),
            is_in_the_cloud: local_settings.is_none(),
        })
    }

    pub fn is_in_the_cloud(&self) -> bool {
        self.is_in_the_cloud
    }

    // why: each Turso round trip is slow, so requests take whichever connection is free instead of queueing behind one
    pub async fn lock(&self) -> MutexGuard<'_, Connection> {
        if let Some(free) = self
            .connections
            .iter()
            .find_map(|connection| connection.try_lock().ok())
        {
            return free;
        }
        let turn = self.next_to_wait_for.fetch_add(1, Ordering::Relaxed);
        self.connections[turn % self.connections.len()].lock().await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use libsql::Builder;

    use super::Database;

    #[tokio::test]
    async fn a_second_request_does_not_wait_while_another_is_using_the_database() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = Builder::new_local(folder.path().join("shared.db"))
            .build()
            .await
            .expect("a database file");
        let connections = vec![file.connect().unwrap(), file.connect().unwrap()];
        let database = Database::prepare_all(connections, None).await.unwrap();

        let _busy = database.lock().await;
        let second = tokio::time::timeout(Duration::from_millis(200), database.lock()).await;

        assert!(second.is_ok());
    }
}
