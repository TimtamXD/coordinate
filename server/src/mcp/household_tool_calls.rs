use serde_json::{Value, json};

use super::agent_context::AgentContext;
use super::arguments::{
    DeleteHouseholdArguments, FeedbackArguments, JoinArguments, NameArguments, PersonArguments,
};
use super::tool_calls::{ToolOutcome, as_text, parse};
use crate::feedback::model::FeedbackDraft;
use crate::households::management::require_owner;
use crate::platform::errors::HouseholdResult;

pub async fn call_household_tool(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let household = &context.household;
    let actor = &context.actor;
    let answer = match tool_name {
        "household_overview" => as_text(&json!({
            "id": household.id(),
            "name": household.name().await?,
            "my_id": actor.member.id,
            "my_role": actor.member.role,
            "people": household.members().await?,
        })),
        "make_join_code" => {
            require_owner(actor)?;
            as_text(
                &context
                    .coordinate
                    .make_new_join_code(household.id())
                    .await?,
            )
        }
        "rename_household" => {
            let naming: NameArguments = parse(arguments)?;
            household.rename(actor, &naming.name).await?;
            "Renamed.".to_string()
        }
        "remove_person" => {
            let person: PersonArguments = parse(arguments)?;
            household.remove_member(actor, &person.person_id).await?;
            "Removed. Their agent key no longer works.".to_string()
        }
        "make_owner" => {
            let person: PersonArguments = parse(arguments)?;
            household.make_owner(actor, &person.person_id).await?;
            "They're an owner now.".to_string()
        }
        "leave_household" => {
            household.leave(actor).await?;
            "You've left this household. This key no longer works.".to_string()
        }
        "delete_household" => {
            let confirmation: DeleteHouseholdArguments = parse(arguments)?;
            household.delete(actor, &confirmation.confirm_name).await?;
            "Deleted, with everything in it. This key no longer works.".to_string()
        }
        _ => return call_account_tool(context, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}

async fn call_account_tool(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let coordinate = &context.coordinate;
    let answer = match tool_name {
        "list_my_households" => {
            let account = coordinate.account_behind(&context.actor).await?;
            as_text(&coordinate.households_of(&account).await?)
        }
        "start_household" => {
            let account = coordinate.account_behind(&context.actor).await?;
            let naming: NameArguments = parse(arguments)?;
            let started = coordinate.start_household(&account, &naming.name).await?;
            let agent_key = coordinate
                .new_agent_key_in(&account, &started.household.id)
                .await?;
            as_text(&json!({
                "household": started.household,
                "join_code": started.join_code,
                "join_code_expires_at": started.join_code_expires_at,
                "agent_key": agent_key,
            }))
        }
        "join_household" => {
            let account = coordinate.account_behind(&context.actor).await?;
            let joining: JoinArguments = parse(arguments)?;
            let joined = coordinate
                .join_household(&account, &joining.code, &context.network)
                .await?;
            let agent_key = coordinate
                .new_agent_key_in(&account, &joined.household.id)
                .await?;
            as_text(&json!({ "household": joined.household, "agent_key": agent_key }))
        }
        _ => return call_personal_tool(context, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}

async fn call_personal_tool(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let household = &context.household;
    let actor = &context.actor;
    let answer = match tool_name {
        "replace_my_key" => as_text(&household.replace_key(actor).await?),
        "send_feedback" => {
            household
                .send_feedback(actor, parse::<FeedbackDraft>(arguments)?)
                .await?;
            "Thanks, sent to the people who run Coordinate.".to_string()
        }
        "list_my_feedback" => as_text(&household.my_feedback(actor).await?),
        "delete_my_feedback" => {
            let feedback: FeedbackArguments = parse(arguments)?;
            household
                .delete_my_feedback(actor, &feedback.feedback_id)
                .await?;
            "Deleted.".to_string()
        }
        _ => return Ok(ToolOutcome::UnknownTool),
    };
    Ok(ToolOutcome::Answer(answer))
}
