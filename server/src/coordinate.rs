use std::sync::{Arc, Mutex};

use chrono::NaiveDateTime;
use libsql::params;

use crate::billing::stripe::Billing;
use crate::household::Household;
use crate::households::model::Hosting;
use crate::members::model::TunnelStatus;
use crate::notifications::push::{Push, PushTransport, WebPushTransport};
use crate::notifications::vapid::PushKeys;
use crate::platform::clock::Clock;
use crate::platform::database::Database;
use crate::platform::errors::HouseholdResult;
use crate::platform::passwords::PasswordGuard;
use crate::platform::rows::fetch_optional;
use crate::platform::secrets::{ServerSecret, random_token};

const SECRET_SETTING: &str = "server_secret";
const SECRET_FROM_ENVIRONMENT: &str = "COORDINATE_SECRET";
const SHORTEST_SECRET: usize = 32;

#[derive(Clone)]
pub struct Coordinate {
    pub(crate) database: Database,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) secret: ServerSecret,
    pub(crate) passwords: PasswordGuard,
    pub(crate) push: Push,
    pub(crate) billing: Option<Billing>,
    tunnel: Arc<Mutex<TunnelStatus>>,
    pub(crate) event_log_tidied: Arc<Mutex<Option<NaiveDateTime>>>,
}

impl Coordinate {
    pub async fn start(
        database: Database,
        clock: impl Clock + 'static,
    ) -> HouseholdResult<Coordinate> {
        let secret = match std::env::var(SECRET_FROM_ENVIRONMENT) {
            Ok(text) if text.trim().len() >= SHORTEST_SECRET => {
                ServerSecret::from_text(text.trim())
            }
            _ => ServerSecret::from_text(&stored_secret(&database).await?),
        };
        let push = Push {
            transport: Arc::new(WebPushTransport::default()),
            keys: Arc::new(PushKeys::from_secret(&secret)),
        };
        let coordinate = Coordinate {
            database,
            clock: Arc::new(clock),
            secret,
            push,
            billing: None,
            passwords: PasswordGuard::default(),
            tunnel: Arc::default(),
            event_log_tidied: Arc::default(),
        };
        coordinate.log_startup().await;
        Ok(coordinate)
    }

    pub fn has_billing(&self) -> bool {
        self.billing.is_some()
    }

    pub fn with_billing(mut self, billing: Billing) -> Coordinate {
        self.billing = Some(billing);
        self
    }

    pub fn with_push_transport(mut self, transport: Arc<dyn PushTransport>) -> Coordinate {
        self.push.transport = transport;
        self
    }

    pub fn hosting(&self) -> Hosting {
        if self.database.is_in_the_cloud() {
            Hosting::Cloud
        } else {
            Hosting::Home
        }
    }

    pub(crate) fn household(&self, household_id: &str) -> Household {
        Household {
            database: self.database.clone(),
            clock: self.clock.clone(),
            secret: self.secret.clone(),
            id: household_id.to_string(),
            push: self.push.clone(),
        }
    }

    pub fn tunnel_opening(&self) {
        self.set_tunnel(TunnelStatus::Opening);
    }

    pub fn set_public_address(&self, address: String) {
        self.set_tunnel(TunnelStatus::Ready { address });
    }

    pub fn tunnel_stopped(&self) {
        self.set_tunnel(TunnelStatus::Stopped);
    }

    pub fn tunnel(&self) -> TunnelStatus {
        self.tunnel
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    fn set_tunnel(&self, status: TunnelStatus) {
        *self
            .tunnel
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = status;
    }
}

async fn stored_secret(database: &Database) -> HouseholdResult<String> {
    let connection = database.lock().await;
    connection
        .execute(
            "INSERT OR IGNORE INTO settings (name, value) VALUES (?1, ?2)",
            params![SECRET_SETTING, random_token()],
        )
        .await?;
    let saved = fetch_optional(
        &connection,
        "SELECT value FROM settings WHERE name = ?1",
        params![SECRET_SETTING],
        |row| Ok(row.get::<String>(0)?),
    )
    .await?;
    saved
        .ok_or_else(|| crate::platform::errors::HouseholdError::Corrupt("the server secret".into()))
}
