use std::sync::{Arc, Mutex};

use crate::members::model::TunnelStatus;
use crate::members::store;
use crate::platform::clock::Clock;
use crate::platform::database::Database;
use crate::platform::errors::HouseholdResult;

#[derive(Clone)]
pub struct Household {
    pub database: Database,
    pub clock: Arc<dyn Clock>,
    tunnel: Arc<Mutex<TunnelStatus>>,
}

impl Household {
    pub fn new(database: Database, clock: impl Clock + 'static) -> Household {
        Household {
            database,
            clock: Arc::new(clock),
            tunnel: Arc::default(),
        }
    }

    pub async fn remember_agent(&self, key: &str, agent_name: &str) -> HouseholdResult<()> {
        store::remember_agent(&*self.database.lock().await, key, agent_name).await
    }

    pub async fn agent_for_key(&self, key: &str) -> HouseholdResult<Option<String>> {
        store::agent_for_key(&*self.database.lock().await, key).await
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
