use axum::Router;
use coordinate::launch::cloud::cloud_app_at;
use coordinate::platform::location::{DatabaseLocation, cloud_location_from_settings};
use libsql::{Builder, Connection};
use tokio::sync::{Mutex, MutexGuard};

const SHARED_CLOUD_ADDRESS: &str = "COORDINATE_TEST_TURSO_URL";
const SHARED_CLOUD_TOKEN: &str = "COORDINATE_TEST_TURSO_TOKEN";
const ANY_TOKEN_FOR_AN_OPEN_SERVER: &str = "open-test-server";
const TABLES_TO_CLEAR: &str = "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE 'libsql_%' AND name NOT LIKE '_litestream%'";

static ONE_SHARED_CLOUD_TEST_AT_A_TIME: Mutex<()> = Mutex::const_new(());

pub struct CloudDatabase {
    pub location: DatabaseLocation,
    _folder: Option<tempfile::TempDir>,
    _turn: MutexGuard<'static, ()>,
}

impl CloudDatabase {
    pub async fn empty() -> CloudDatabase {
        let turn = ONE_SHARED_CLOUD_TEST_AT_A_TIME.lock().await;
        match std::env::var(SHARED_CLOUD_ADDRESS).ok() {
            Some(address) => CloudDatabase::shared_libsql_server(address, turn).await,
            None => CloudDatabase::file_standing_in_for_turso(turn),
        }
    }

    async fn shared_libsql_server(address: String, turn: MutexGuard<'static, ()>) -> CloudDatabase {
        let token = std::env::var(SHARED_CLOUD_TOKEN)
            .unwrap_or_else(|_| ANY_TOKEN_FOR_AN_OPEN_SERVER.to_string());
        let location =
            cloud_location_from_settings(Some(address), Some(token)).expect("libSQL server");
        clear_every_table(&connect(&location).await).await;
        CloudDatabase {
            location,
            _folder: None,
            _turn: turn,
        }
    }

    fn file_standing_in_for_turso(turn: MutexGuard<'static, ()>) -> CloudDatabase {
        let folder = tempfile::tempdir().expect("folder");
        let address = format!("file:{}", folder.path().join("household.db").display());
        let location = cloud_location_from_settings(Some(address), None).expect("file address");
        CloudDatabase {
            location,
            _folder: Some(folder),
            _turn: turn,
        }
    }

    pub async fn function_starts(&self) -> Router {
        cloud_app_at(&self.location)
            .await
            .expect("the Vercel function starts")
    }

    pub async fn already_holds(&self, statements: &str) {
        connect(&self.location)
            .await
            .execute_batch(statements)
            .await
            .expect("earlier data");
    }
}

async fn connect(location: &DatabaseLocation) -> Connection {
    let database = match location {
        DatabaseLocation::LocalFile(path) => Builder::new_local(path).build().await,
        DatabaseLocation::Turso { address, token } => {
            Builder::new_remote(address.clone(), token.clone())
                .build()
                .await
        }
    };
    database.expect("database").connect().expect("connection")
}

async fn clear_every_table(connection: &Connection) {
    let mut tables = connection.query(TABLES_TO_CLEAR, ()).await.expect("tables");
    let mut drops = String::from("PRAGMA foreign_keys = OFF;");
    while let Some(table) = tables.next().await.expect("table") {
        let name: String = table.get(0).expect("table name");
        drops.push_str(&format!("DROP TABLE IF EXISTS \"{name}\";"));
    }
    connection.execute_batch(&drops).await.expect("cleared");
}
