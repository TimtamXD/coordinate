use serde_json::{Value, json};

use super::agent_context::AgentContext;
use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::billing::model::PlanChoice;
use crate::platform::errors::HouseholdResult;

pub fn billing_tools() -> Vec<Value> {
    vec![
        tool(
            "read_billing",
            "Read the household's plan on hosted Coordinate: the free trial and days left, or the paid plan (monthly A$4.99 or yearly A$49) and when it renews or ends, whether the household can still change things, and who the owners are. Prices are in Australian cents.",
            json!({}),
            &[],
        ),
        tool(
            "start_checkout",
            "Owners only. Get a link to Stripe's secure payment page for the monthly or yearly plan. Give the link to the person you act for: they pay there with Apple Pay or a card, and the link works for 24 hours. Paying during the trial keeps the trial end date. You never see or type card details.",
            json!({ "plan": { "type": "string", "enum": ["monthly", "yearly"] } }),
            &["plan"],
        ),
        tool(
            "manage_billing",
            "Owners only. Get a link to Stripe's page where the person can switch between monthly and yearly, update their card, see receipts or cancel.",
            json!({}),
            &[],
        ),
    ]
}

pub async fn call_billing_tool(
    context: &AgentContext,
    tool_name: &str,
    arguments: &Value,
) -> HouseholdResult<ToolOutcome> {
    let coordinate = &context.coordinate;
    let household_id = context.household.id();
    let actor = &context.actor;
    let answer = match tool_name {
        "read_billing" => as_text(&coordinate.billing_view(household_id, actor).await?),
        "start_checkout" => {
            let choice: PlanChoice = parse(arguments.clone())?;
            as_text(
                &coordinate
                    .start_checkout(household_id, actor, choice.plan)
                    .await?,
            )
        }
        "manage_billing" => as_text(&coordinate.manage_billing(household_id, actor).await?),
        _ => return Ok(ToolOutcome::UnknownTool),
    };
    Ok(ToolOutcome::Answer(answer))
}
