use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::platform::clock::Clock;
use crate::platform::database::Database;

#[derive(Clone)]
pub struct Household {
    pub database: Database,
    pub clock: Arc<dyn Clock>,
    agent_names: Arc<Mutex<HashMap<String, String>>>,
}

impl Household {
    pub fn new(database: Database, clock: impl Clock + 'static) -> Household {
        Household {
            database,
            clock: Arc::new(clock),
            agent_names: Arc::default(),
        }
    }

    pub fn remember_agent(&self, key: &str, agent_name: String) {
        self.agent_names
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(key.to_string(), agent_name);
    }

    pub fn agent_for_key(&self, key: &str) -> Option<String> {
        self.agent_names
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(key)
            .cloned()
    }
}
