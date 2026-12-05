use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::household::Household;
use crate::members::model::Actor;
use crate::notifications::model::{InboxSeen, PingDraft, ReminderDraft, SettingsChange};
use crate::platform::errors::HouseholdResult;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PingArguments {
    person: String,
    message: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReminderArguments {
    person: Option<String>,
    message: String,
    at: String,
}

#[derive(Debug, Deserialize)]
struct PingIdArguments {
    ping_id: String,
}

#[derive(Debug, Deserialize)]
struct ReminderIdArguments {
    reminder_id: String,
}

fn message_field() -> Value {
    json!({ "type": "string", "maxLength": 140 })
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "ping_someone",
            "Send someone in this home a ping now: a banner on their phone or computer if they turned banners on, and a note on their Today page. For something that needs them soon. At most 3 pings to one person in 10 minutes. Leave out passwords and private details.",
            json!({ "person": { "type": "string", "description": "Their name" }, "message": message_field() }),
            &["person", "message"],
        ),
        tool(
            "list_pings",
            "Pings for the person you act for that they haven't marked got yet (for_you), and pings they sent (sent), from the last 7 days.",
            json!({}),
            &[],
        ),
        tool(
            "mark_ping_read",
            "Mark a ping to the person you act for as got, so it leaves their Today page.",
            json!({ "ping_id": { "type": "string" } }),
            &["ping_id"],
        ),
        tool(
            "read_notifications",
            "Everything that reached the person you act for in the last 30 days, newest first: pings, reminders that went off, and chore reminders. is_new marks what arrived since they last opened their inbox. Reading doesn't clear their bell; use mark_notifications_seen when they've seen it.",
            json!({}),
            &[],
        ),
        tool(
            "mark_notifications_seen",
            "Mark the inbox of the person you act for as seen, up to the newest `at` you showed them (leave it out for everything until now): clears their bell and those pings on Today.",
            json!({ "up_to": { "type": "string", "description": "The `at` of the newest item you showed them" } }),
            &[],
        ),
        tool(
            "set_reminder",
            "Remind someone in this home (or the person you act for, if you leave out person) at a time. `at` is the local time of the person you act for, like 2026-12-05T18:00, or a full time with an offset. Use it for calendar events too: remind before the event starts.",
            json!({ "person": { "type": "string" }, "message": message_field(), "at": { "type": "string" } }),
            &["message", "at"],
        ),
        tool(
            "list_reminders",
            "Reminders coming up that the person you act for set, or that are for them. Times are UTC.",
            json!({}),
            &[],
        ),
        tool(
            "cancel_reminder",
            "Cancel a reminder coming up. restore_reminder brings it back.",
            json!({ "reminder_id": { "type": "string" } }),
            &["reminder_id"],
        ),
        tool(
            "restore_reminder",
            "Bring back a reminder that was cancelled, if its time hasn't come.",
            json!({ "reminder_id": { "type": "string" } }),
            &["reminder_id"],
        ),
        tool(
            "notification_settings",
            "What reaches the person you act for: pings, reminders, quiet overnight (10 pm to 7 am), minutes before chores, and their time zone.",
            json!({}),
            &[],
        ),
        tool(
            "change_notification_settings",
            "Change what reaches the person you act for. Only ask when they want it changed.",
            json!({
                "pings": { "type": "boolean" },
                "reminders": { "type": "boolean" },
                "quiet_overnight": { "type": "boolean" },
                "minutes_before_chores": { "type": "integer", "enum": [0, 15, 30, 60] },
                "time_zone": { "type": "string", "description": "Like Australia/Sydney" }
            }),
            &[],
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
        "ping_someone" => {
            let arguments: PingArguments = parse(arguments)?;
            let to = household.member_named(&arguments.person).await?.id;
            as_text(
                &household
                    .ping(
                        actor,
                        PingDraft {
                            to,
                            message: arguments.message,
                        },
                    )
                    .await?,
            )
        }
        "list_pings" => as_text(&household.pings(actor).await?),
        "mark_ping_read" => {
            household
                .mark_ping_read(actor, &parse::<PingIdArguments>(arguments)?.ping_id)
                .await?;
            "Marked as got.".to_string()
        }
        "read_notifications" => as_text(&household.inbox(actor).await?),
        "mark_notifications_seen" => {
            household
                .mark_inbox_seen(actor, parse::<InboxSeen>(arguments)?)
                .await?;
            "Marked as seen.".to_string()
        }
        "set_reminder" => as_text(&set_reminder(household, actor, parse(arguments)?).await?),
        "list_reminders" => as_text(&household.upcoming_reminders(actor).await?),
        "cancel_reminder" => {
            household
                .cancel_reminder(actor, &parse::<ReminderIdArguments>(arguments)?.reminder_id)
                .await?;
            "Cancelled. Use restore_reminder to bring it back.".to_string()
        }
        "restore_reminder" => as_text(
            &household
                .restore_reminder(actor, &parse::<ReminderIdArguments>(arguments)?.reminder_id)
                .await?,
        ),
        "notification_settings" => as_text(&household.notification_settings(actor).await?),
        "change_notification_settings" => as_text(
            &household
                .change_notification_settings(actor, parse::<SettingsChange>(arguments)?)
                .await?,
        ),
        _ => return super::avatar_tools::call(household, actor, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}

async fn set_reminder(
    household: &Household,
    actor: &Actor,
    arguments: ReminderArguments,
) -> HouseholdResult<crate::notifications::model::Reminder> {
    let for_member_id = match arguments.person {
        Some(name) => Some(household.member_named(&name).await?.id),
        None => None,
    };
    let draft = ReminderDraft {
        for_member_id,
        message: arguments.message,
        at: arguments.at,
    };
    household.set_reminder(actor, draft).await
}
