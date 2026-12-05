mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::{TestHome, call, rpc, tool_text};

#[tokio::test]
async fn an_agent_without_a_key_cannot_connect() {
    let home = TestHome::set_up().await;

    let reply = home
        .anonymous("POST", "/mcp", Some(rpc("initialize", json!({}))))
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_agent_can_start_a_session_and_learns_the_server_name() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/mcp",
            Some(rpc(
                "initialize",
                json!({"protocolVersion": "2025-06-18", "clientInfo": {"name": "Claude"}}),
            )),
        )
        .await;

    assert_eq!(
        reply.body["result"]["serverInfo"]["name"],
        json!("coordinate")
    );
}

#[tokio::test]
async fn an_agent_can_see_the_household_tools() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("POST", "/mcp", Some(rpc("tools/list", json!({}))))
        .await;

    let names: Vec<_> = reply.body["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool["name"].clone())
        .collect();
    assert!(
        names.contains(&json!("add_chore"))
            && names.contains(&json!("add_item"))
            && names.contains(&json!("post_conversation_note"))
    );
}

#[tokio::test]
async fn an_agent_can_add_a_chore_for_the_person_whose_key_it_holds() {
    let home = TestHome::set_up().await;

    home.as_alex("POST", "/mcp", Some(call("add_chore", json!({"title": "Vacuum the lounge", "assignee": "Alex", "starts_at": "2026-12-05T09:00:00"})))).await;
    let chores = home.as_alex("GET", "/api/chores", None).await;

    assert_eq!(chores.body[0]["assignee_id"], json!(home.alex_id));
}

#[tokio::test]
async fn an_agent_can_give_a_chore_to_another_person_by_name() {
    let home = TestHome::set_up().await;
    let (sam_id, _) = home.invite_sam().await;

    home.as_alex(
        "POST",
        "/mcp",
        Some(call(
            "add_chore",
            json!({"title": "Bins out", "assignee": "sam"}),
        )),
    )
    .await;
    let chores = home.as_alex("GET", "/api/chores", None).await;

    assert_eq!(chores.body[0]["assignee_id"], json!(sam_id));
}

#[tokio::test]
async fn an_unknown_person_comes_back_as_a_tool_error_the_agent_can_read() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/mcp",
            Some(call(
                "add_chore",
                json!({"title": "Bins out", "assignee": "Jordan"}),
            )),
        )
        .await;

    assert_eq!(
        (
            reply.body["result"]["isError"].clone(),
            tool_text(&reply.body).contains("Jordan")
        ),
        (json!(true), true)
    );
}

#[tokio::test]
async fn an_agent_can_add_food_and_ask_what_to_use_soon() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/mcp", Some(call("add_item", json!({"name": "Milk", "place": "fridge", "quantity": 1, "unit": "L", "use_by": "2026-12-06"})))).await;

    let reply = home
        .as_alex(
            "POST",
            "/mcp",
            Some(call("what_needs_attention", json!({}))),
        )
        .await;

    assert!(tool_text(&reply.body).contains("Milk"));
}

#[tokio::test]
async fn an_agent_changes_are_labelled_with_the_agent_name_in_the_activity_feed() {
    let home = TestHome::set_up().await;
    home.as_alex(
        "POST",
        "/mcp",
        Some(rpc("initialize", json!({"clientInfo": {"name": "Claude"}}))),
    )
    .await;

    home.as_alex(
        "POST",
        "/mcp",
        Some(call("add_to_shopping_list", json!({"name": "Oat milk"}))),
    )
    .await;
    let activity = home.as_alex("GET", "/api/activity", None).await;

    assert_eq!(activity.body[0]["agent"], json!("Claude"));
}

#[tokio::test]
async fn an_unknown_tool_is_a_protocol_error() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("POST", "/mcp", Some(call("launch_rockets", json!({}))))
        .await;

    assert_eq!(reply.body["error"]["code"], json!(-32602));
}

#[tokio::test]
async fn an_unknown_method_is_reported_as_not_found() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("POST", "/mcp", Some(rpc("resources/explode", json!({}))))
        .await;

    assert_eq!(reply.body["error"]["code"], json!(-32601));
}

#[tokio::test]
async fn a_notification_gets_an_empty_accepted_reply() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/mcp",
            Some(json!({"jsonrpc": "2.0", "method": "notifications/initialized"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn a_voice_note_from_an_agent_lands_in_the_inbox() {
    let home = TestHome::set_up().await;

    home.as_alex(
        "POST",
        "/mcp",
        Some(call(
            "post_conversation_note",
            json!({"transcript": "We need oat milk", "summary": "Shopping"}),
        )),
    )
    .await;
    let notes = home.as_alex("GET", "/api/notes", None).await;

    assert_eq!(notes.body[0]["transcript"], json!("We need oat milk"));
}

#[tokio::test]
async fn an_agent_that_only_takes_a_web_address_can_connect_with_the_key_in_the_address() {
    let home = TestHome::set_up().await;

    let reply = home
        .anonymous(
            "POST",
            &format!("/mcp/{}", home.alex_key),
            Some(rpc("tools/list", json!({}))),
        )
        .await;

    assert!(reply.body["result"]["tools"].is_array());
}

#[tokio::test]
async fn a_made_up_key_in_the_address_is_turned_away() {
    let home = TestHome::set_up().await;

    let reply = home
        .anonymous(
            "POST",
            "/mcp/guessed-key",
            Some(rpc("tools/list", json!({}))),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_server_answers_in_the_protocol_version_the_agent_asked_for_when_it_knows_it() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/mcp",
            Some(rpc("initialize", json!({"protocolVersion": "2025-03-26"}))),
        )
        .await;

    assert_eq!(reply.body["result"]["protocolVersion"], json!("2025-03-26"));
}
