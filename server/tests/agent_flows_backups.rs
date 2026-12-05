mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_download_a_backup_and_restore_it_into_a_new_household() {
    let filled = FilledHome::set_up().await;
    let new_place = filled.alex_starts_a_new_household().await;
    let key_there = filled.home.alex.new_agent_key(&new_place).await;

    let backup = filled
        .home
        .alex_agent_uses("download_backup", json!({}))
        .await
        .json();
    let preview = agent_uses(
        &filled.home.app,
        &key_there,
        "restore_backup",
        json!({"backup": backup.clone()}),
    )
    .await
    .json();
    let restored = agent_uses(
        &filled.home.app,
        &key_there,
        "restore_backup",
        json!({"backup": backup, "confirm": true}),
    )
    .await
    .json();

    assert_eq!(preview["is_restored"], json!(false));
    assert_eq!(restored["is_restored"], json!(true));
    let chores = filled
        .alex_in(&new_place, "GET", "/api/chores", None)
        .await
        .body;
    assert_eq!(names_in(&chores), vec!["Take the bins out"]);
}

#[tokio::test]
async fn an_agent_can_download_one_list_as_a_spreadsheet() {
    let filled = FilledHome::set_up().await;

    let answer = filled
        .home
        .alex_agent_uses("download_spreadsheet", json!({"list": "shopping"}))
        .await;

    assert!(!answer.is_error);
    assert!(
        answer.text.starts_with("Name,Added by,Bought at"),
        "{}",
        answer.text
    );
}

#[tokio::test]
async fn an_agent_acting_for_a_member_cannot_download_or_restore_a_backup() {
    let filled = FilledHome::set_up().await;
    let sam = filled.sam_joins_as_member().await;
    let sams_key = sam.new_agent_key(&filled.home.household_id).await;

    let download = agent_uses(&filled.home.app, &sams_key, "download_backup", json!({})).await;
    let restore = agent_uses(
        &filled.home.app,
        &sams_key,
        "restore_backup",
        json!({"backup": {}}),
    )
    .await;

    assert!(download.is_error);
    assert!(restore.is_error);
}

#[tokio::test]
async fn an_agent_is_told_plainly_when_its_backup_is_not_a_coordinate_backup() {
    let filled = FilledHome::set_up().await;

    let answer = filled
        .home
        .alex_agent_uses("restore_backup", json!({"backup": {"chores": []}}))
        .await;

    assert!(answer.is_error);
    assert!(
        answer.text.contains("isn't a Coordinate backup"),
        "{}",
        answer.text
    );
}
