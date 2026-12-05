mod support;

use coordinate::app::build_app;
use coordinate::platform::clock::FixedClock;
use coordinate::platform::database::Database;
use coordinate::platform::location::DatabaseLocation;
use serde_json::json;
use support::{SATURDAY_MORNING, call, moment, rpc, send};

async fn app_on(file: &std::path::Path) -> axum::Router {
    let database = Database::open(&DatabaseLocation::LocalFile(file.to_path_buf()))
        .await
        .expect("database file");
    build_app(database, FixedClock::at(moment(SATURDAY_MORNING)))
}

#[tokio::test]
async fn the_home_is_still_there_after_coordinate_restarts() {
    let folder = tempfile::tempdir().expect("folder");
    let file = folder.path().join("household.db");
    let first_run = app_on(&file).await;
    send(
        &first_run,
        "POST",
        "/api/setup",
        None,
        Some(json!({"home_name": "Our place", "your_name": "Alex"})),
    )
    .await;

    let second_run = app_on(&file).await;
    let status = send(&second_run, "GET", "/api/status", None, None).await;

    assert_eq!(status.body["home_name"], "Our place");
}

#[tokio::test]
async fn an_agent_is_still_named_in_the_activity_after_coordinate_restarts() {
    let folder = tempfile::tempdir().expect("folder");
    let file = folder.path().join("household.db");
    let first_run = app_on(&file).await;
    let setup = send(
        &first_run,
        "POST",
        "/api/setup",
        None,
        Some(json!({"home_name": "Our place", "your_name": "Alex"})),
    )
    .await;
    let key = setup.body["key"].as_str().expect("key").to_string();
    send(
        &first_run,
        "POST",
        "/mcp",
        Some(&key),
        Some(rpc("initialize", json!({"clientInfo": {"name": "Grok"}}))),
    )
    .await;

    let second_run = app_on(&file).await;
    send(
        &second_run,
        "POST",
        "/mcp",
        Some(&key),
        Some(call(
            "add_item",
            json!({"name": "Milk", "place": "fridge", "quantity": 1}),
        )),
    )
    .await;
    let activity = send(&second_run, "GET", "/api/activity", Some(&key), None).await;

    assert_eq!(activity.body[0]["agent"], "Grok");
}

#[tokio::test]
async fn a_conversation_note_saved_by_version_0_1_still_shows_its_time() {
    let folder = tempfile::tempdir().expect("folder");
    let file = folder.path().join("household.db");
    let app = app_on(&file).await;
    let setup = send(
        &app,
        "POST",
        "/api/setup",
        None,
        Some(json!({"home_name": "Our place", "your_name": "Alex"})),
    )
    .await;
    let key = setup.body["key"].as_str().expect("key").to_string();
    let alex_id = setup.body["member"]["id"].as_str().expect("id").to_string();
    let old_file = libsql::Builder::new_local(&file)
        .build()
        .await
        .expect("file");
    old_file
        .connect()
        .expect("connection")
        .execute(
            "INSERT INTO notes (id, member_id, agent, transcript, summary, posted_at) VALUES ('old-note', ?1, 'Claude', 'Sam does the bins on Tuesday', 'Bins', '2026-12-04 19:30:00')",
            [alex_id],
        )
        .await
        .expect("old note");

    let notes = send(&app, "GET", "/api/notes", Some(&key), None).await;

    assert_eq!(notes.body[0]["posted_at"], "2026-12-04T19:30:00");
}
