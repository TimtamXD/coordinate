use super::model::{AgentRename, AgentSighting, HouseholdAgent, Nickname};
use super::store::{agents_seen_in, nicknames_in, save_nickname};
use crate::household::Household;
use crate::members::model::Actor;
use crate::oauth::rules::tidy_app_name;
use crate::platform::errors::{HouseholdError, HouseholdResult};

fn shown_agent(sighting: AgentSighting, nicknames: &[Nickname], actor: &Actor) -> HouseholdAgent {
    let name = nicknames
        .iter()
        .find(|nickname| {
            nickname.member_id == sighting.member_id && nickname.agent_name == sighting.given_name
        })
        .map_or_else(
            || sighting.given_name.clone(),
            |nickname| nickname.nickname.clone(),
        );
    HouseholdAgent {
        name,
        is_mine: sighting.member_id == actor.member.id,
        given_name: sighting.given_name,
        person: sighting.person,
        member_id: sighting.member_id,
        connection_id: sighting.connection_id,
        last_used_at: sighting.last_used_at,
    }
}

impl Household {
    pub async fn agents(&self, actor: &Actor) -> HouseholdResult<Vec<HouseholdAgent>> {
        let connection = self.database.lock().await;
        let nicknames = nicknames_in(&connection, &self.id).await?;
        let sightings = agents_seen_in(&connection, &self.id).await?;
        Ok(sightings
            .into_iter()
            .map(|sighting| shown_agent(sighting, &nicknames, actor))
            .collect())
    }

    pub async fn rename_agent(&self, actor: &Actor, rename: AgentRename) -> HouseholdResult<()> {
        let nickname = tidy_app_name(Some(&rename.name), "");
        if nickname.is_empty() {
            return Err(HouseholdError::Invalid("Give the agent a name".into()));
        }
        let agent = self
            .agents(actor)
            .await?
            .into_iter()
            .find(|agent| {
                agent.is_mine && (agent.name == rename.agent || agent.given_name == rename.agent)
            })
            .ok_or_else(|| HouseholdError::NotFound("That agent".into()))?;
        let nickname = Nickname {
            member_id: actor.member.id.clone(),
            agent_name: agent.given_name,
            nickname,
        };
        save_nickname(&*self.database.lock().await, &nickname).await
    }
}
