mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::TestHome;

#[tokio::test]
async fn every_change_is_written_to_the_activity_feed_with_who_made_it() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/chores", Some(json!({"title": "Bins out"})))
        .await;

    let reply = home.as_alex("GET", "/api/activity", None).await;

    assert_eq!(
        (
            reply.body[0]["summary"].clone(),
            reply.body[0]["member_name"].clone()
        ),
        (json!("Added chore: Bins out"), json!("Alex"))
    );
}

#[tokio::test]
async fn undoing_an_added_chore_removes_it() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/chores", Some(json!({"title": "Bins out"})))
        .await;
    let activity = home.as_alex("GET", "/api/activity", None).await;
    let entry_id = activity.body[0]["id"].as_str().expect("entry id");

    home.as_alex("POST", &format!("/api/activity/{entry_id}/undo"), None)
        .await;
    let chores = home.as_alex("GET", "/api/chores", None).await;

    assert_eq!(chores.body, json!([]));
}

#[tokio::test]
async fn undoing_a_change_in_amount_puts_the_old_amount_back() {
    let home = TestHome::set_up().await;
    let eggs = home
        .as_alex(
            "POST",
            "/api/items",
            Some(json!({"name": "Eggs", "place": "fridge", "quantity": 12})),
        )
        .await;
    let eggs_id = eggs.body["id"].as_str().expect("eggs id");
    home.as_alex(
        "POST",
        &format!("/api/items/{eggs_id}/adjust"),
        Some(json!({"change": -3})),
    )
    .await;
    let activity = home.as_alex("GET", "/api/activity", None).await;
    let latest_id = activity.body[0]["id"].as_str().expect("entry id");

    home.as_alex("POST", &format!("/api/activity/{latest_id}/undo"), None)
        .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(items.body[0]["quantity"], json!(12.0));
}

#[tokio::test]
async fn undoing_a_removed_item_brings_it_back() {
    let home = TestHome::set_up().await;
    let eggs = home
        .as_alex(
            "POST",
            "/api/items",
            Some(json!({"name": "Eggs", "place": "fridge", "quantity": 12})),
        )
        .await;
    let eggs_id = eggs.body["id"].as_str().expect("eggs id");
    home.as_alex("DELETE", &format!("/api/items/{eggs_id}"), None)
        .await;
    let activity = home.as_alex("GET", "/api/activity", None).await;
    let latest_id = activity.body[0]["id"].as_str().expect("entry id");

    home.as_alex("POST", &format!("/api/activity/{latest_id}/undo"), None)
        .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(items.body[0]["name"], json!("Eggs"));
}

#[tokio::test]
async fn the_same_change_cannot_be_undone_twice() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/chores", Some(json!({"title": "Bins out"})))
        .await;
    let activity = home.as_alex("GET", "/api/activity", None).await;
    let entry_id = activity.body[0]["id"].as_str().expect("entry id");
    home.as_alex("POST", &format!("/api/activity/{entry_id}/undo"), None)
        .await;

    let second = home
        .as_alex("POST", &format!("/api/activity/{entry_id}/undo"), None)
        .await;

    assert_eq!(second.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn an_agent_note_keeps_the_transcript_and_who_sent_it() {
    let home = TestHome::set_up().await;
    let transcript = "Sam does bins Sunday night, I'll vacuum Saturday morning.";
    home.as_alex("POST", "/api/notes", Some(json!({"agent": "Claude", "transcript": transcript, "summary": "Split the weekend chores"}))).await;

    let reply = home.as_alex("GET", "/api/notes", None).await;

    assert_eq!(
        (
            reply.body[0]["transcript"].clone(),
            reply.body[0]["member_name"].clone()
        ),
        (json!(transcript), json!("Alex"))
    );
}

#[tokio::test]
async fn an_older_change_cannot_be_undone_over_a_newer_one() {
    let home = TestHome::set_up().await;
    let eggs = home
        .as_alex(
            "POST",
            "/api/items",
            Some(json!({"name": "Eggs", "place": "fridge", "quantity": 12})),
        )
        .await;
    let eggs_id = eggs.body["id"].as_str().expect("eggs id");
    home.as_alex(
        "POST",
        &format!("/api/items/{eggs_id}/adjust"),
        Some(json!({"change": -3})),
    )
    .await;
    home.as_alex(
        "POST",
        &format!("/api/items/{eggs_id}/adjust"),
        Some(json!({"change": -2})),
    )
    .await;
    let activity = home.as_alex("GET", "/api/activity", None).await;
    let older_id = activity.body[1]["id"].as_str().expect("older entry id");

    let reply = home
        .as_alex("POST", &format!("/api/activity/{older_id}/undo"), None)
        .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(
        (reply.status, items.body[0]["quantity"].clone()),
        (StatusCode::CONFLICT, json!(7.0))
    );
}

#[tokio::test]
async fn once_the_newer_change_is_undone_the_older_one_can_be_too() {
    let home = TestHome::set_up().await;
    let eggs = home
        .as_alex(
            "POST",
            "/api/items",
            Some(json!({"name": "Eggs", "place": "fridge", "quantity": 12})),
        )
        .await;
    let eggs_id = eggs.body["id"].as_str().expect("eggs id");
    home.as_alex(
        "POST",
        &format!("/api/items/{eggs_id}/adjust"),
        Some(json!({"change": -3})),
    )
    .await;
    home.as_alex(
        "POST",
        &format!("/api/items/{eggs_id}/adjust"),
        Some(json!({"change": -2})),
    )
    .await;
    let activity = home.as_alex("GET", "/api/activity", None).await;
    let newer_id = activity.body[0]["id"].as_str().expect("newer entry id");
    let older_id = activity.body[1]["id"].as_str().expect("older entry id");

    home.as_alex("POST", &format!("/api/activity/{newer_id}/undo"), None)
        .await;
    home.as_alex("POST", &format!("/api/activity/{older_id}/undo"), None)
        .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(items.body[0]["quantity"], json!(12.0));
}
