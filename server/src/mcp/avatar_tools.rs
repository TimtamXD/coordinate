use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, parse};
use super::tool_catalogue::tool;
use crate::avatars::choices::{agent_choices, person_choices};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

#[derive(Debug, Deserialize)]
struct PersonAvatarArguments {
    avatar: String,
}

#[derive(Debug, Deserialize)]
struct AgentAvatarArguments {
    avatar: String,
    agent: Option<String>,
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "set_person_avatar",
            "Pick the avatar the person you act for shows with, everywhere in Coordinate.",
            json!({ "avatar": { "type": "string", "enum": person_choices() } }),
            &["avatar"],
        ),
        tool(
            "set_agent_avatar",
            "Pick the robot avatar of one of the person's own agents. Leave out agent to pick your own.",
            json!({
                "avatar": { "type": "string", "enum": agent_choices() },
                "agent": { "type": "string", "description": "One of the person's agents, as named by list_agents. Defaults to you." }
            }),
            &["avatar"],
        ),
    ]
}

fn agent_to_change(actor: &Actor, named: Option<String>) -> HouseholdResult<String> {
    named.or_else(|| actor.agent.clone()).ok_or_else(|| {
        HouseholdError::Invalid(
            "Coordinate doesn't know your name yet, so give agent (see list_agents).".into(),
        )
    })
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "set_person_avatar" => {
            let pick: PersonAvatarArguments = parse(arguments)?;
            household.set_person_avatar(actor, &pick.avatar).await?;
            format!("Saved. {} now shows as {}.", actor.member.name, pick.avatar)
        }
        "set_agent_avatar" => {
            let pick: AgentAvatarArguments = parse(arguments)?;
            let agent = agent_to_change(actor, pick.agent)?;
            household
                .set_agent_avatar(actor, &agent, &pick.avatar)
                .await?;
            format!("Saved. {agent} now shows as {}.", pick.avatar)
        }
        _ => return super::games_tools::call(household, actor, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}
