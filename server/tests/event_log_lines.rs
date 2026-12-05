use coordinate::event_log::model::{EventKind, NewEvent, WhoAsked};
use coordinate::event_log::service::log_line;
use serde_json::{Value, json};

fn a_tool_call_that_was_not_found() -> NewEvent {
    NewEvent {
        kind: EventKind::ToolCall,
        name: "tick_off_chore".into(),
        outcome: "not_found",
        status: None,
        duration_ms: 12,
        who_asked: WhoAsked {
            household_id: Some("household-1".into()),
            member_id: Some("member-1".into()),
            agent: Some("Claude".into()),
        },
    }
}

#[test]
fn the_hosting_logs_get_each_event_as_one_line_of_json() {
    let event = a_tool_call_that_was_not_found();

    let line = log_line(&event);

    let parsed: Value = serde_json::from_str(&line).expect("json");
    assert_eq!(
        (line.lines().count(), parsed["coordinate_event"].clone()),
        (
            1,
            json!({
                "kind": "tool_call",
                "name": "tick_off_chore",
                "outcome": "not_found",
                "duration_ms": 12,
                "household_id": "household-1",
                "member_id": "member-1",
                "agent": "Claude"
            })
        )
    );
}
