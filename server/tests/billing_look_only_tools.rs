mod support;

use coordinate::billing::look_only::{TOOLS_ALLOWED_WHILE_LOOK_ONLY, tool_changes_things};
use serde_json::json;
use support::*;

async fn offered_tool_names() -> Vec<String> {
    let home = BillingHome::set_up().await;
    let tools = send(
        &home.home.app,
        "POST",
        "/mcp",
        Some(&home.home.alex_key),
        Some(rpc("tools/list", json!({}))),
    )
    .await;
    tools.body["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool["name"].as_str().expect("name").to_string())
        .collect()
}

#[tokio::test]
async fn every_tool_allowed_while_look_only_is_a_real_tool() {
    let offered = offered_tool_names().await;

    let unknown: Vec<&&str> = TOOLS_ALLOWED_WHILE_LOOK_ONLY
        .iter()
        .filter(|name| !offered.iter().any(|offered| offered == **name))
        .collect();

    assert!(unknown.is_empty(), "not offered: {unknown:?}");
}

#[tokio::test]
async fn tools_that_add_or_change_household_things_wait_for_a_plan() {
    let changing = [
        "add_chore",
        "tick_off_chore",
        "add_item",
        "change_amount",
        "add_to_shopping_list",
        "mark_bought",
        "undo_change",
        "ping_someone",
        "set_reminder",
        "rename_household",
        "invite_link",
    ];

    let let_through: Vec<&&str> = changing
        .iter()
        .filter(|name| !tool_changes_things(name))
        .collect();

    assert!(let_through.is_empty(), "{let_through:?}");
}

#[tokio::test]
async fn a_new_tool_nobody_has_classified_waits_for_a_plan() {
    assert!(tool_changes_things("some_tool_added_next_year"));
}

#[tokio::test]
async fn after_the_trial_an_agent_can_still_download_a_backup() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(31).await;

    let backup = home
        .home
        .alex_agent_uses("download_backup", json!({}))
        .await;

    assert!(!backup.is_error, "{}", backup.text);
}

#[tokio::test]
async fn after_the_trial_an_owner_can_still_check_a_backup_file_before_restoring() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(31).await;

    let checking = home
        .alex_sees("POST", "/api/backup/restore/preview", Some(json!({})))
        .await;

    assert_ne!(
        checking.status,
        axum::http::StatusCode::PAYMENT_REQUIRED,
        "{}",
        checking.text
    );
}
