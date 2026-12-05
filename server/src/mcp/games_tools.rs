use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, parse};
use super::tool_catalogue::tool;
use crate::games::goal::{BIGGEST_GOAL_MINUTES, LONGEST_TREAT_NAME, SMALLEST_GOAL_MINUTES};
use crate::games::model::TeamGoalChange;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

#[derive(Debug, Deserialize)]
struct ShowGamesArguments {
    shown: bool,
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "read_progress",
            "Read the household's games: the streak (days in a row with chores ticked off, one free rest day a week), this week's team goal and treat, and the sticker book. Everything is shared by the household and never says who did what. If games_shown is false, the person has hidden the games, so don't bring them up.",
            json!({}),
            &[],
        ),
        tool(
            "set_team_goal",
            "Set the household's treat and weekly team goal in chore minutes. It applies to this week and the weeks after. A treat already earned this week stays earned.",
            json!({
                "treat": { "type": "string", "description": format!("What the household earns, like Takeaway Friday. Up to {LONGEST_TREAT_NAME} characters.") },
                "goal_minutes": { "type": "integer", "minimum": SMALLEST_GOAL_MINUTES, "maximum": BIGGEST_GOAL_MINUTES }
            }),
            &["treat", "goal_minutes"],
        ),
        tool(
            "show_games",
            "Show or hide the streak, team goal and sticker book on the dashboard for the person you act for.",
            json!({ "shown": { "type": "boolean" } }),
            &["shown"],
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
        "read_progress" => serde_json::to_string(&household.progress(actor).await?)?,
        "set_team_goal" => {
            let change: TeamGoalChange = parse(arguments)?;
            household.set_team_goal(change).await?;
            "Saved. The team goal and treat now show on the dashboard.".to_string()
        }
        "show_games" => {
            let choice: ShowGamesArguments = parse(arguments)?;
            household.show_games(actor, choice.shown).await?;
            if choice.shown {
                "The games now show on the dashboard."
            } else {
                "The games are hidden for this person."
            }
            .to_string()
        }
        _ => return super::backup_tools::call(household, actor, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}
