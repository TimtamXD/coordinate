use std::sync::Arc;

use crate::notifications::push::Push;
use crate::platform::clock::Clock;
use crate::platform::database::Database;
use crate::platform::secrets::ServerSecret;

#[derive(Clone)]
pub struct Household {
    pub(crate) database: Database,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) secret: ServerSecret,
    pub(crate) id: String,
    pub(crate) push: Push,
}

impl Household {
    pub fn id(&self) -> &str {
        &self.id
    }
}
