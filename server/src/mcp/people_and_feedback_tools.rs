use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::feedback::model::FeedbackDraft;
use crate::household::Household;
use crate::members::model::{Actor, NewMember};
use crate::platform::errors::HouseholdResult;

#[derive(Debug, Deserialize)]
struct FeedbackArguments {
    feedback_id: String,
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "invite_person",
            "Add someone to the home. Their key is in the reply, shown only this once: tell the person to hand it over privately, and never repeat it anywhere else.",
            json!({ "name": { "type": "string" } }),
            &["name"],
        ),
        tool(
            "read_inbox",
            "The latest conversation notes agents posted to the dashboard inbox, newest first.",
            json!({}),
            &[],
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
        "invite_person" => as_text(&household.invite(parse::<NewMember>(arguments)?).await?),
        "read_inbox" => as_text(&household.notes().await?),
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
        _ => return Ok(ToolOutcome::UnknownTool),
    };
    Ok(ToolOutcome::Answer(answer))
}
