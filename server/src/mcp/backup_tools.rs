use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, parse};
use super::tool_catalogue::tool;
use crate::backup::reading::backup_from_value;
use crate::backup::restore::RestoreStep;
use crate::backup::spreadsheet::list_called;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

#[derive(Debug, Deserialize)]
struct SpreadsheetArguments {
    list: String,
}

#[derive(Debug, Deserialize)]
struct RestoreArguments {
    backup: Value,
    #[serde(default)]
    confirm: bool,
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "download_backup",
            "Owners only. The whole household as one backup: chores, fridge and house, shopping, notes and the list of changes. It never holds passwords, keys, emails, pings or reminders. Keep it private, it holds everyone's things. Pass it unchanged to restore_backup to bring things back.",
            json!({}),
            &[],
        ),
        tool(
            "download_spreadsheet",
            "Owners only. One list as CSV text for a spreadsheet. Spreadsheets can't be restored; use download_backup for that.",
            json!({ "list": { "type": "string", "enum": ["chores", "fridge-and-house", "shopping"] } }),
            &["list"],
        ),
        tool(
            "restore_backup",
            "Owners only. Add back what's missing from a backup made by download_backup. Nothing already here is deleted or changed, and running it twice adds nothing. Without confirm it only says what it would add: show the person that, and only call again with confirm true once they agree. Chores go to the person here with the same name, else nobody.",
            json!({
                "backup": { "type": "object", "description": "The backup exactly as download_backup gave it" },
                "confirm": { "type": "boolean", "description": "true to add the things; leave out to preview" }
            }),
            &["backup"],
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
        "download_backup" => serde_json::to_string(&household.download_backup(actor).await?)?,
        "download_spreadsheet" => {
            let choice: SpreadsheetArguments = parse(arguments)?;
            household
                .spreadsheet(actor, list_called(&choice.list)?)
                .await?
        }
        "restore_backup" => {
            let request: RestoreArguments = parse(arguments)?;
            let step = if request.confirm {
                RestoreStep::Restore
            } else {
                RestoreStep::Preview
            };
            let summary = household
                .restore_backup(actor, &backup_from_value(request.backup)?, step)
                .await?;
            serde_json::to_string(&summary)?
        }
        _ => return Ok(ToolOutcome::UnknownTool),
    };
    Ok(ToolOutcome::Answer(answer))
}
