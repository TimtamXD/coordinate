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
            "Join another household with its 8-digit code. Returns a new agent key for it; keep that key to act there.",
            json!({ "code": { "type": "string" } }),
            &["code"],
        ),
        tool(
            "replace_my_key",
            "Make a new agent key for this person. The current key stops working at once.",
            json!({}),
            &[],
        ),
        tool(
            "send_feedback",
            "Send an idea, a problem or praise to the people who run Coordinate.",
            json!({ "kind": { "type": "string", "enum": ["idea", "broken", "praise"] }, "message": { "type": "string" } }),
            &["kind", "message"],
        ),
        tool(
            "list_my_feedback",
            "Feedback this person has sent.",
            json!({}),
            &[],
        ),
        tool(
            "delete_my_feedback",
            "Delete one piece of this person's feedback.",
            json!({ "feedback_id": { "type": "string" } }),
            &["feedback_id"],
        ),
    ]
}
