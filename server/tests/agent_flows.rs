mod support;

use serde_json::{Value, json};
use support::{TestHome, call};

struct AgentReply {
    text: String,
    is_error: bool,
}

impl AgentReply {
    fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or(Value::Null)
    }
}

async fn agent(home: &TestHome, tool: &str, arguments: Value) -> AgentReply {
    let reply = home
        .as_alex("POST", "/mcp", Some(call(tool, arguments)))
        .await;
    AgentReply {
        text: reply.body["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        is_error: reply.body["result"]["isError"] == json!(true),
    }
}

async fn latest_change_id(home: &TestHome, summary: &str) -> String {
    let changes = agent(home, "recent_changes", json!({})).await.json();
    changes
        .as_array()
        .expect("changes")
        .iter()
        .find(|change| change["summary"] == json!(summary))
        .and_then(|change| change["id"].as_str())
        .expect("change id")
        .to_string()
}

#[tokio::test]
async fn an_agent_can_plan_a_chore() {
    let home = TestHome::set_up().await;

    agent(
        &home,
        "add_chore",
        json!({"title": "Vacuum the lounge", "assignee": "Alex", "starts_at": "2026-12-05T18:30:00"}),
    )
    .await;
    let week = agent(
        &home,
        "list_chores",
        json!({"from": "2026-11-30", "to": "2026-12-06"}),
    )
    .await;

    assert!(week.text.contains("Vacuum the lounge"));
}

#[tokio::test]
async fn an_agent_can_save_a_chore_for_later() {
    let home = TestHome::set_up().await;

    agent(&home, "add_chore", json!({"title": "Clean the shower"})).await;
    let chores = agent(&home, "list_chores", json!({})).await;

    assert!(chores.text.contains("Clean the shower"));
}

#[tokio::test]
async fn an_agent_can_tick_off_a_chore_and_undo_it() {
    let home = TestHome::set_up().await;
    let chore = agent(
        &home,
        "add_chore",
        json!({"title": "Water the plants", "starts_at": "2026-12-05T18:00:00"}),
    )
    .await
    .json();
    agent(&home, "tick_off_chore", json!({"chore_id": chore["id"]})).await;
    let change_id = latest_change_id(&home, "Ticked off: Water the plants").await;

    let undone = agent(&home, "undo_change", json!({"change_id": change_id})).await;

    assert!(!undone.is_error && undone.json()["undone_at"].is_string());
}

#[tokio::test]
async fn an_agent_can_add_food_to_the_fridge() {
    let home = TestHome::set_up().await;

    agent(
        &home,
        "add_item",
        json!({"name": "Milk", "place": "fridge", "quantity": 1, "unit": "L", "use_by": "2026-12-06"}),
    )
    .await;
    let attention = agent(&home, "what_needs_attention", json!({})).await;

    assert!(attention.text.contains("Milk"));
}

#[tokio::test]
async fn an_agent_can_use_one_of_something() {
    let home = TestHome::set_up().await;
    agent(
        &home,
        "add_item",
        json!({"name": "Eggs", "place": "fridge", "quantity": 12}),
    )
    .await;

    agent(
        &home,
        "change_amount",
        json!({"name": "Eggs", "change": -1}),
    )
    .await;
    let fridge = agent(&home, "list_inventory", json!({"place": "fridge"})).await;

    assert_eq!(fridge.json()[0]["quantity"], json!(11.0));
}

#[tokio::test]
async fn an_agent_can_look_in_an_empty_pantry() {
    let home = TestHome::set_up().await;

    let pantry = agent(&home, "list_inventory", json!({"place": "pantry"})).await;

    assert_eq!(pantry.json(), json!([]));
}

#[tokio::test]
async fn an_agent_is_told_why_an_older_change_cannot_be_undone_yet() {
    let home = TestHome::set_up().await;
    agent(
        &home,
        "add_item",
        json!({"name": "Eggs", "place": "fridge", "quantity": 12}),
    )
    .await;
    agent(
        &home,
        "change_amount",
        json!({"name": "Eggs", "change": -1}),
    )
    .await;
    let older_change = latest_change_id(&home, "Eggs now 11").await;
    agent(
        &home,
        "change_amount",
        json!({"name": "Eggs", "change": -1}),
    )
    .await;

    let refusal = agent(&home, "undo_change", json!({"change_id": older_change})).await;

    assert!(refusal.is_error && refusal.text.contains("Undo that first"));
}

#[tokio::test]
async fn an_agent_can_invite_someone_and_their_key_works() {
    let home = TestHome::set_up().await;

    let invitation = agent(&home, "invite_person", json!({"name": "Sam"}))
        .await
        .json();
    let sam_key = invitation["key"].as_str().expect("Sam's key");
    let sam = home.with_key(sam_key, "GET", "/api/members/me", None).await;

    assert_eq!(sam.body["name"], json!("Sam"));
}

#[tokio::test]
async fn an_agent_can_read_the_inbox_it_posted_to() {
    let home = TestHome::set_up().await;
    agent(
        &home,
        "post_conversation_note",
        json!({"transcript": "We need oat milk", "summary": "Shopping"}),
    )
    .await;

    let inbox = agent(&home, "read_inbox", json!({})).await;

    assert!(inbox.text.contains("We need oat milk"));
}

#[tokio::test]
async fn an_agent_can_send_list_and_delete_feedback() {
    let home = TestHome::set_up().await;
    agent(
        &home,
        "send_feedback",
        json!({"kind": "idea", "message": "Let chores repeat on weekdays only"}),
    )
    .await;
    let sent = agent(&home, "list_my_feedback", json!({})).await.json();

    agent(
        &home,
        "delete_feedback",
        json!({"feedback_id": sent[0]["id"]}),
    )
    .await;
    let after = agent(&home, "list_my_feedback", json!({})).await;

    assert_eq!(
        (sent[0]["message"].clone(), after.json()),
        (json!("Let chores repeat on weekdays only"), json!([]))
    );
}

#[tokio::test]
async fn an_agent_sending_blank_feedback_is_told_words_are_needed() {
    let home = TestHome::set_up().await;

    let refusal = agent(
        &home,
        "send_feedback",
        json!({"kind": "broken", "message": "   "}),
    )
    .await;

    assert!(refusal.is_error && refusal.text.contains("Write a few words first."));
}

#[tokio::test]
async fn an_agent_can_remove_a_chore() {
    let home = TestHome::set_up().await;
    let chore = agent(&home, "add_chore", json!({"title": "Descale the kettle"}))
        .await
        .json();

    agent(&home, "remove_chore", json!({"chore_id": chore["id"]})).await;
    let chores = agent(&home, "list_chores", json!({})).await;

    assert!(!chores.text.contains("Descale the kettle"));
}

#[tokio::test]
async fn an_agent_can_remove_an_item_by_name() {
    let home = TestHome::set_up().await;
    agent(
        &home,
        "add_item",
        json!({"name": "Old jam", "place": "fridge", "quantity": 1}),
    )
    .await;

    agent(&home, "remove_item", json!({"name": "Old jam"})).await;
    let fridge = agent(&home, "list_inventory", json!({"place": "fridge"})).await;

    assert_eq!(fridge.json(), json!([]));
}
