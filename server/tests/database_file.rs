mod support;

use coordinate::app::build_app;
use coordinate::platform::clock::FixedClock;
use coordinate::platform::database::Database;
use coordinate::platform::location::DatabaseLocation;
use serde_json::json;
use support::{Person, SATURDAY_MORNING, TestHome, call, moment, rpc, send};

async fn app_on(file: &std::path::Path) -> axum::Router {
    let database = Database::open(&DatabaseLocation::LocalFile(file.to_path_buf()))
        .await
        .expect("database file");
    build_app(database, FixedClock::at(moment(SATURDAY_MORNING))).await
}

#[tokio::test]
async fn your_account_and_household_are_still_there_after_coordinate_restarts() {
    let folder = tempfile::tempdir().expect("folder");
    let file = folder.path().join("household.db");
    TestHome::set_up_on(app_on(&file).await).await;

    let second_run = app_on(&file).await;
    let alex = Person::signs_in(&second_run, "Alex").await;
    let account = alex.send("GET", "/api/account", None).await;

    assert_eq!(account.body["households"][0]["name"], "Our place");
}

#[tokio::test]
async fn an_agent_is_still_named_in_the_activity_after_coordinate_restarts() {
    let folder = tempfile::tempdir().expect("folder");
    let file = folder.path().join("household.db");
    let home = TestHome::set_up_on(app_on(&file).await).await;
    home.as_alex(
        "POST",
        "/mcp",
        Some(rpc("initialize", json!({"clientInfo": {"name": "Grok"}}))),
    )
    .await;

    let second_run = app_on(&file).await;
    send(
        &second_run,
        "POST",
        "/mcp",
        Some(&home.alex_key),
        Some(call(
            "add_item",
            json!({"name": "Milk", "place": "fridge", "quantity": 1}),
        )),
    )
    .await;
    let activity = send(
        &second_run,
        "GET",
        "/api/activity",
        Some(&home.alex_key),
        None,
    )
    .await;

    assert_eq!(activity.body[0]["agent"], "Grok");
}
