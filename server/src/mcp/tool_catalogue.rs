use serde_json::{Value, json};

const PLACES: [&str; 4] = ["fridge", "freezer", "pantry", "house"];
const CADENCES: [&str; 5] = ["once", "daily", "weekly", "fortnightly", "monthly"];
const LOCAL_TIME: &str = "Local household time, like 2026-12-05T09:00:00";

pub(super) fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "required": required }
    })
}

fn item_fields() -> Value {
    json!({
        "name": { "type": "string" },
        "place": { "type": "string", "enum": PLACES },
        "quantity": { "type": "number", "minimum": 0, "description": "Defaults to 1" },
        "unit": { "type": "string", "description": "Like L, kg, bag or pack" },
        "use_by": { "type": "string", "format": "date", "description": "Best-before or use-by date, YYYY-MM-DD" },
        "low_at": { "type": "number", "description": "Warn when the amount drops to this" }
    })
}

fn day_range() -> Value {
    json!({ "from": { "type": "string", "format": "date" }, "to": { "type": "string", "format": "date" } })
}

pub fn household_tools() -> Vec<Value> {
    let mut tools = chore_tools();
    tools.extend(inventory_tools());
    tools.extend(conversation_tools());
    tools.extend(super::people_and_feedback_tools::catalogue());
    tools.extend(super::notification_tools::catalogue());
    tools.extend(super::avatar_tools::catalogue());
    tools.extend(super::games_tools::catalogue());
    tools.extend(super::backup_tools::catalogue());
    tools.extend(super::household_catalogue::people_and_household_tools());
    tools.extend(super::household_catalogue::account_tools());
    tools
}

fn chore_tools() -> Vec<Value> {
    let chore_fields = json!({
        "title": { "type": "string" },
        "assignee": { "type": "string", "description": "A person's name, as listed by list_people" },
        "cadence": { "type": "string", "enum": CADENCES },
        "minutes": { "type": "integer", "minimum": 1 },
        "starts_at": { "type": "string", "description": LOCAL_TIME }
    });
    let mut change_fields = chore_fields.clone();
    change_fields["chore_id"] = json!({ "type": "string" });
    vec![
        tool(
            "who_am_i",
            "Who this key belongs to, and their calendar link.",
            json!({}),
            &[],
        ),
        tool("list_people", "Everyone in the home.", json!({}), &[]),
        tool(
            "list_chores",
            "Chores planned in a date range, plus chores not planned yet.",
            day_range(),
            &[],
        ),
        tool(
            "add_chore",
            "Add a chore, optionally giving it to someone at a time. It appears in their calendar. If they also want it in Todoist, use your Todoist tool too.",
            chore_fields,
            &["title"],
        ),
        tool(
            "change_chore",
            "Move, rename or hand over a chore.",
            change_fields,
            &["chore_id"],
        ),
        tool(
            "tick_off_chore",
            "Mark a chore done. Repeating chores move to their next time.",
            json!({ "chore_id": { "type": "string" } }),
            &["chore_id"],
        ),
        tool(
            "remove_chore",
            "Delete a chore that is no longer needed. It can be undone with undo_change.",
            json!({ "chore_id": { "type": "string" } }),
            &["chore_id"],
        ),
        tool(
            "fair_share",
            "How many chores and minutes each person has in a date range.",
            day_range(),
            &[],
        ),
    ]
}

fn inventory_tools() -> Vec<Value> {
    vec![
        tool(
            "list_inventory",
            "What is in the fridge, freezer, pantry or house.",
            json!({ "place": { "type": "string", "enum": PLACES } }),
            &[],
        ),
        tool(
            "add_item",
            "Add food or a household item.",
            item_fields(),
            &["name", "place"],
        ),
        tool(
            "add_items",
            "Add several items at once, for example everything you can see in a photo of the fridge or a receipt. Read best-before or use-by dates off the packaging when visible. Nothing is saved if any item is invalid.",
            json!({
                "items": {
                    "type": "array",
                    "minItems": 1,
                    "items": {
                        "type": "object",
                        "properties": item_fields(),
                        "required": ["name", "place"]
                    }
                }
            }),
            &["items"],
        ),
        tool(
            "change_amount",
            "Use up or top up an item by name, like change -3 for three eggs used.",
            json!({ "name": { "type": "string" }, "change": { "type": "number" } }),
            &["name", "change"],
        ),
        tool(
            "remove_item",
            "Remove an item by name, for example when it was thrown out. It can be undone with undo_change.",
            json!({ "name": { "type": "string" } }),
            &["name"],
        ),
        tool(
            "what_needs_attention",
            "Food to use soon and things running low.",
            json!({}),
            &[],
        ),
        tool("list_shopping", "The shared shopping list.", json!({}), &[]),
        tool(
            "add_to_shopping_list",
            "Add something to buy.",
            json!({ "name": { "type": "string" } }),
            &["name"],
        ),
        tool(
            "mark_bought",
            "Tick something off the shopping list.",
            json!({ "entry_id": { "type": "string" } }),
            &["entry_id"],
        ),
    ]
}

fn conversation_tools() -> Vec<Value> {
    vec![
        tool(
            "post_conversation_note",
            "Post a transcript (for example from a voice note) and your summary to the dashboard inbox. Post it before making the changes it describes.",
            json!({ "transcript": { "type": "string" }, "summary": { "type": "string" } }),
            &["transcript"],
        ),
        tool(
            "recent_changes",
            "The latest changes anyone made, newest first.",
            json!({}),
            &[],
        ),
        tool(
            "undo_change",
            "Undo one change from recent_changes.",
            json!({ "change_id": { "type": "string" } }),
            &["change_id"],
        ),
    ]
}
