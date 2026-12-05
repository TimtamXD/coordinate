mod support;

use serde_json::{Value, json};
use support::{Person, TestHome, ToolAnswer, agent_uses};

async fn agent(home: &TestHome, tool: &str, arguments: Value) -> ToolAnswer {
    home.alex_agent_uses(tool, arguments).await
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
async fn an_agent_can_invite_someone_with_a_join_code() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let invitation = agent(&home, "make_join_code", json!({})).await.json();
    sam.joins_with(invitation["join_code"].as_str().expect("join code"))
        .await;
    let people = agent(&home, "household_overview", json!({})).await.json();

    assert_eq!(people["people"][1]["name"], json!("Sam"));
}

#[tokio::test]
async fn an_agent_can_start_a_household() {
    let home = TestHome::set_up().await;

    let started = agent(&home, "start_household", json!({"name": "Beach house"}))
        .await
        .json();
    let new_key = started["agent_key"].as_str().expect("new key");
    let there = agent_uses(&home.app, new_key, "household_overview", json!({})).await;

    assert_eq!(there.json()["name"], json!("Beach house"));
}

#[tokio::test]
async fn an_agent_can_join_with_a_code() {
    let home = TestHome::set_up().await;
    let jordan = Person::signs_up(&home.app, "Jordan").await;
    let theirs = jordan.starts_household("Jordan's place").await;

    let wrong = agent(&home, "join_household", json!({"code": "00000000"})).await;
    let joined = agent(&home, "join_household", json!({"code": theirs.join_code}))
        .await
        .json();

    assert_eq!(
        (wrong.is_error, joined["household"]["name"].clone()),
        (true, json!("Jordan's place"))
    );
}

#[tokio::test]
async fn an_agent_can_manage_a_household() {
    let home = TestHome::set_up().await;
    let (sam_id, sam_key) = home.invite_sam().await;

    let before = agent(&home, "household_overview", json!({})).await.json();
    agent(&home, "remove_person", json!({"person_id": sam_id})).await;
    let new_code = agent(&home, "make_join_code", json!({})).await.json();
    let with_sam_key = home.with_key(&sam_key, "GET", "/api/items", None).await;

    assert_eq!(
        (
            before["people"].as_array().map(Vec::len),
            with_sam_key.status.as_u16(),
            new_code["join_code"].as_str().map(str::len),
        ),
        (Some(2), 401, Some(8))
    );
}

#[tokio::test]
async fn an_agent_can_leave_a_household() {
    let home = TestHome::set_up().await;
    let (_, sam_key) = home.invite_sam().await;

    let left = agent_uses(&home.app, &sam_key, "leave_household", json!({})).await;
    let people = agent(&home, "household_overview", json!({})).await.json();

    assert_eq!(
        (left.is_error, people["people"].as_array().map(Vec::len)),
        (false, Some(1))
    );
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
