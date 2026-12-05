use super::choices::{checked_agent_avatar, checked_person_avatar};
use super::model::ChosenAgentAvatar;
use super::store::{save_agent_avatar, save_person_avatar};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

impl Household {
    pub async fn set_person_avatar(&self, actor: &Actor, avatar: &str) -> HouseholdResult<()> {
        let avatar = checked_person_avatar(avatar)?;
        save_person_avatar(&*self.database.lock().await, &actor.member.id, &avatar).await
    }

    pub async fn set_agent_avatar(
        &self,
        actor: &Actor,
        agent: &str,
        avatar: &str,
    ) -> HouseholdResult<()> {
        let avatar = checked_agent_avatar(avatar)?;
        let own_agent = self
            .agents(actor)
            .await?
            .into_iter()
            .find(|candidate| {
                candidate.is_mine && (candidate.name == agent || candidate.given_name == agent)
            })
            .ok_or_else(|| HouseholdError::NotFound("That agent of yours".into()))?;
        let chosen = ChosenAgentAvatar {
            member_id: actor.member.id.clone(),
            agent_name: own_agent.given_name,
            avatar,
        };
        save_agent_avatar(&*self.database.lock().await, &chosen).await
    }
}
