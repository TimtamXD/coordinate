mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn an_owners_agent_sees_which_tools_were_used_and_that_they_worked() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("add_chore", json!({"title": "Water the plants"}))
        .await;

    let log = home.alex_agent_uses("read_event_log", json!({})).await;

    let tool_call = &logged_tool_calls(&log.json())[0];
    assert_eq!(
        (&tool_call["name"], &tool_call["outcome"]),
        (&json!("add_chore"), &json!("ok"))
    );
}

#[tokio::test]
async fn each_tool_call_records_how_long_it_took_and_who_made_it() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("list_chores", json!({})).await;

    let log = home.alex_agent_uses("read_event_log", json!({})).await;

    let tool_call = &logged_tool_calls(&log.json())[0];
    assert_eq!(
        (
            tool_call["duration_ms"].is_u64(),
            &tool_call["member_id"],
            &tool_call["happened_at"]
        ),
        (true, &json!(home.alex_id), &json!("2026-12-05T08:00:00"))
    );
}

#[tokio::test]
async fn the_agent_that_made_a_call_is_named_in_the_log() {
    let home = TestHome::set_up().await;
    home.as_alex(
        "POST",
        "/mcp",
        Some(rpc("initialize", json!({"clientInfo": {"name": "Claude"}}))),
    )
    .await;
    home.alex_agent_uses("list_chores", json!({})).await;

    let log = home.alex_agent_uses("read_event_log", json!({})).await;

    assert_eq!(logged_tool_calls(&log.json())[0]["agent"], json!("Claude"));
}

#[tokio::test]
async fn a_failed_tool_call_records_the_kind_of_problem_but_not_its_wording() {
    let home = TestHome::set_up().await;
    let failed = home
        .alex_agent_uses("tick_off_chore", json!({"chore_id": "no-such-chore"}))
        .await;

    let log = home.alex_agent_uses("read_event_log", json!({})).await;

    let tool_call = &logged_tool_calls(&log.json())[0];
    assert_eq!(
        (&tool_call["outcome"], log.text.contains(&failed.text)),
        (&json!("not_found"), false)
    );
}

#[tokio::test]
async fn a_made_up_tool_name_is_logged_as_an_unknown_tool_not_as_typed() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("remind me about the clinic visit", json!({}))
        .await;

    let log = home.alex_agent_uses("read_event_log", json!({})).await;

    assert_eq!(
        (
            logged_tool_calls(&log.json())[0]["name"].clone(),
            log.text.contains("clinic")
        ),
        (json!("unknown_tool"), false)
    );
}

#[tokio::test]
async fn the_dashboard_requests_are_logged_by_route_with_their_result() {
    let home = TestHome::set_up().await;
    home.alex
        .in_household(&home.household_id, "GET", "/api/chores", None)
        .await;

    let log = home
        .alex
        .in_household(&home.household_id, "GET", "/api/event-log", None)
        .await;

    let request = log
        .body
        .as_array()
        .expect("log")
        .iter()
        .find(|event| event["name"] == json!("GET /api/chores"))
        .cloned()
        .expect("chores request logged");
    assert_eq!(
        (&request["kind"], &request["status"], &request["outcome"]),
        (&json!("request"), &json!(200), &json!("ok"))
    );
}

#[tokio::test]
async fn a_request_that_fails_records_the_kind_of_problem() {
    let home = TestHome::set_up().await;
    home.alex
        .in_household(
            &home.household_id,
            "DELETE",
            "/api/chores/no-such-chore",
            None,
        )
        .await;

    let log = home
        .alex
        .in_household(&home.household_id, "GET", "/api/event-log", None)
        .await;

    let failed = log
        .body
        .as_array()
        .expect("log")
        .iter()
        .find(|event| event["name"] == json!("DELETE /api/chores/{chore_id}"))
        .cloned()
        .expect("failed request logged");
    assert_eq!(
        (&failed["status"], &failed["outcome"]),
        (&json!(404), &json!("not_found"))
    );
}

#[tokio::test]
async fn someone_who_is_not_an_owner_cannot_read_the_event_log() {
    let home = TestHome::set_up().await;
    let (_, sam_key) = home.invite_sam().await;

    let log = agent_uses(&home.app, &sam_key, "read_event_log", json!({})).await;

    assert!(log.is_error);
}

#[tokio::test]
async fn someone_who_is_not_an_owner_cannot_open_the_event_log_in_the_dashboard() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;

    let log = sam
        .in_household(&home.household_id, "GET", "/api/event-log", None)
        .await;

    assert_eq!(log.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_household_never_sees_another_households_events() {
    let home = TestHome::set_up().await;
    let jordan = Person::signs_up(&home.app, "Jordan").await;
    let jordans_place = jordan.starts_household("Jordan's place").await;
    let jordans_key = jordan.new_agent_key(&jordans_place.id).await;
    agent_uses(&home.app, &jordans_key, "add_item", milk()).await;

    let log = home.alex_agent_uses("read_event_log", json!({})).await;

    assert!(!logged_names(&log.json()).contains(&"add_item".to_string()));
}

#[tokio::test]
async fn events_older_than_thirty_days_are_cleared_away() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let home = TestHome::set_up_on(app_with_clock(&clock).await).await;
    home.alex_agent_uses("add_item", milk()).await;
    clock.move_on(chrono::Duration::days(31));

    let log = home.alex_agent_uses("read_event_log", json!({})).await;

    assert!(!logged_names(&log.json()).contains(&"add_item".to_string()));
}

#[tokio::test]
async fn nothing_secret_or_personal_is_ever_stored_in_the_event_log() {
    let (app, database) = app_and_database().await;
    let home = TestHome::set_up_on(app).await;
    sign_in(&home.app, &email_for("Alex"), WRONG_PASSWORD).await;
    home.sam_joins().await;
    home.alex_agent_uses(
        "add_item",
        json!({"name": "Pregnancy test", "place": "house"}),
    )
    .await;
    send(
        &home.app,
        "POST",
        &format!("/mcp/{}", home.alex_key),
        None,
        Some(call("list_chores", json!({}))),
    )
    .await;

    let stored = everything_in_the_event_log(&database).await;

    let secrets = [
        PASSWORD,
        WRONG_PASSWORD,
        &email_for("Alex"),
        &home.join_code,
        &home.alex_key,
        "Pregnancy",
    ];
    assert_eq!(
        secrets
            .iter()
            .filter(|secret| stored.contains(**secret))
            .collect::<Vec<_>>(),
        Vec::<&&str>::new(),
        "stored log: {stored}"
    );
}

#[tokio::test]
async fn sign_in_attempts_are_logged_with_their_result() {
    let (app, database) = app_and_database().await;
    let home = TestHome::set_up_on(app).await;
    sign_in(&home.app, &email_for("Alex"), WRONG_PASSWORD).await;

    let stored = everything_in_the_event_log(&database).await;

    assert!(
        stored.contains("POST /api/account/sign-in") && stored.contains("not_signed_in"),
        "stored log: {stored}"
    );
}

#[tokio::test]
async fn each_server_start_is_logged_with_how_it_is_hosted_and_its_version() {
    let (_, database) = app_and_database().await;

    let stored = everything_in_the_event_log(&database).await;

    assert!(
        stored.contains(&format!(
            "\"startup\") Text(\"home v{}\")",
            env!("CARGO_PKG_VERSION")
        )),
        "stored log: {stored}"
    );
}

#[tokio::test]
async fn deleting_a_household_leaves_nothing_of_it_in_the_event_log() {
    let (app, database) = app_and_database().await;
    let home = TestHome::set_up_on(app).await;
    home.alex_agent_uses("delete_household", json!({"confirm_name": "Our place"}))
        .await;

    let stored = everything_in_the_event_log(&database).await;

    assert!(!stored.contains(&home.household_id), "stored log: {stored}");
}
