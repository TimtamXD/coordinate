use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::agents::model::AgentRename;
use crate::feedback::model::FeedbackDraft;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

#[derive(Debug, Deserialize)]
struct FeedbackArguments {
    feedback_id: String,
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "read_inbox",
            "The latest conversation notes agents posted to the dashboard inbox, newest first.",
            json!({}),
            &[],
        ),
        tool(
            "list_agents",
            "The AI agents working in this household: each one's name, the person it works for, and whether it's yours.",
            json!({}),
            &[],
        ),
        tool(
            "rename_agent",
            "Give one of your own agents a new name. It shows on every change that agent made, past and future.",
            json!({
                "agent": { "type": "string", "description": "The agent's current name" },
                "name": { "type": "string", "maxLength": 60 }
            }),
            &["agent", "name"],
        ),
        tool(
            "send_feedback",
            "Send feedback about Coordinate for the person you act for. It stays in this home and only they can see it. Leave out passwords, keys and other people's private details.",
            json!({
                "kind": { "type": "string", "enum": ["idea", "broken", "praise"] },
                "message": { "type": "string", "maxLength": 2000 }
            }),
            &["kind", "message"],
        ),
        tool(
            "list_my_feedback",
            "Feedback the person you act for has sent, newest first.",
            json!({}),
            &[],
        ),
        tool(
            "delete_feedback",
            "Delete one piece of the person's own feedback, for good.",
            json!({ "feedback_id": { "type": "string" } }),
            &["feedback_id"],
        ),
    ]
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "read_inbox" => as_text(&household.notes().await?),
        "list_agents" => as_text(&household.agents(actor).await?),
        "rename_agent" => {
            household
                .rename_agent(actor, parse::<AgentRename>(arguments)?)
                .await?;
            "Renamed.".to_string()
        }
        "send_feedback" => {
            household
                .send_feedback(actor, parse::<FeedbackDraft>(arguments)?)
                .await?;
            "Saved. Only the person you act for can see it.".to_string()
        }
        "list_my_feedback" => as_text(&household.my_feedback(actor).await?),
        "delete_feedback" => {
            household
                .delete_my_feedback(actor, &parse::<FeedbackArguments>(arguments)?.feedback_id)
                .await?;
            "Deleted.".to_string()
        }
        _ => {
            return super::notification_tools::call(household, actor, tool_name, arguments).await;
        }
    };
    Ok(ToolOutcome::Answer(answer))
}
