use serde_json::{Value, json};

use super::tool_catalogue::tool;

const PERSON: &str = "A person's id, as listed by household_overview";

fn person() -> Value {
    json!({ "person_id": { "type": "string", "description": PERSON } })
}

fn name() -> Value {
    json!({ "name": { "type": "string" } })
}

pub fn people_and_household_tools() -> Vec<Value> {
    vec![
        tool(
            "server_region_advice",
            "On a Vercel copy: whether Coordinate's server runs far from its database (which makes it slow), and which Vercel Function Region to switch to. null when all is well.",
            json!({}),
            &[],
        ),
        tool(
            "household_overview",
            "This household's name, your role, and everyone in it with their roles.",
            json!({}),
            &[],
        ),
        tool(
            "make_join_code",
            "Owners only. Make a new 8-digit join code, valid for 7 days, to share with someone joining. The old code stops working.",
            json!({}),
            &[],
        ),
        tool(
            "invite_link",
            "Owners only. The household's invite link, valid for 7 days, made if there isn't one. Share this server's address followed by link_path. Anyone with it can join, and an AI app can be added with it.",
            json!({}),
            &[],
        ),
        tool(
            "stop_invite_link",
            "Owners only. Stop the current invite link straight away. People already in stay in.",
            json!({}),
            &[],
        ),
        tool(
            "rename_household",
            "Owners only. Rename this household.",
            name(),
            &["name"],
        ),
        tool(
            "remove_person",
            "Owners only. Remove someone who isn't an owner. Their agent key stops working at once.",
            person(),
            &["person_id"],
        ),
        tool(
            "make_owner",
            "Owners only. Make someone else an owner too.",
            person(),
            &["person_id"],
        ),
        tool(
            "leave_household",
            "Leave this household. This key stops working. The only owner must hand over first.",
            json!({}),
            &[],
        ),
        tool(
            "delete_household",
            "Owners only, and only when nobody else is left. Deletes the household and everything in it. Ask the person to type its exact name.",
            json!({ "confirm_name": { "type": "string", "description": "The household's exact name, as the person typed it" } }),
            &["confirm_name"],
        ),
        tool(
            "read_event_log",
            "Owners only. The last 30 days of this household's event log, newest first: each request and tool call with its outcome and how long it took. It never holds what people typed.",
            json!({}),
            &[],
        ),
    ]
}

pub fn account_tools() -> Vec<Value> {
    vec![
        tool(
            "list_my_households",
            "Every household this person is in, with their role.",
            json!({}),
            &[],
        ),
        tool(
            "start_household",
            "Start a new household with this person as owner. Returns its join code and a new agent key for it; keep that key to act there.",
            name(),
            &["name"],
        ),
        tool(
            "join_household",
            "Join another household with its 8-digit code or invite link. Returns a new agent key for it; keep that key to act there.",
            json!({ "code": { "type": "string" } }),
            &["code"],
        ),
        tool(
            "replace_my_key",
            "Make a new agent key for this person. The current key stops working at once.",
            json!({}),
            &[],
        ),
    ]
}
