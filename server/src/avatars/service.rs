use super::choices::{agent_avatar, checked_agent_avatar, checked_person_avatar};
use super::model::AgentLook;
use super::store::{agents_in_household, save_agent_avatar, save_person_avatar};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

impl Household {
    pub async fn agents(&self) -> HouseholdResult<Vec<AgentLook>> {
        let stored = agents_in_household(&*self.database.lock().await, &self.id).await?;
        Ok(stored
            .into_iter()
            .map(|agent| AgentLook {
                avatar: agent_avatar(&agent.name, agent.chosen),
                name: agent.name,
            })
            .collect())
    }

    pub async fn set_person_avatar(&self, actor: &Actor, avatar: &str) -> HouseholdResult<()> {
        let avatar = checked_person_avatar(avatar)?;
        save_person_avatar(&*self.database.lock().await, &actor.member.id, &avatar).await
    }

    pub async fn set_agent_avatar(&self, agent_name: &str, avatar: &str) -> HouseholdResult<()> {
        let avatar = checked_agent_avatar(avatar)?;
        let known = self
            .agents()
            .await?
            .into_iter()
            .find(|agent| agent.name.eq_ignore_ascii_case(agent_name.trim()))
            .ok_or_else(|| HouseholdError::NotFound(format!("An agent called {agent_name}")))?;
        save_agent_avatar(&*self.database.lock().await, &self.id, &known.name, &avatar).await
    }
}
