mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_member_cannot_restore_or_preview() {
    let filled = FilledHome::set_up().await;
    let backup = filled.alex_downloads_backup().await;
    let sam = filled.sam_joins_as_member().await;

    let preview = sam
        .in_household(
            &filled.home.household_id,
            "POST",
            RESTORE_PREVIEW,
            Some(backup.clone()),
        )
        .await;
    let restore = sam
        .in_household(&filled.home.household_id, "POST", RESTORE, Some(backup))
        .await;

    assert_eq!(preview.status, StatusCode::FORBIDDEN);
    assert_eq!(restore.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_file_that_is_not_a_backup_is_refused_and_nothing_changes() {
    let filled = FilledHome::set_up().await;

    let reply = filled
        .alex_sends("POST", RESTORE, Some(json!({"name": "a spreadsheet"})))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.body["code"], json!("not_a_backup"));
}

#[tokio::test]
async fn a_file_that_is_not_even_json_is_refused_as_not_a_backup() {
    let filled = FilledHome::set_up().await;

    let reply = filled
        .home
        .alex
        .visit()
        .in_household(&filled.home.household_id)
        .send_file(RESTORE_PREVIEW, "Name,Place\nMilk,fridge".to_string())
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.body["code"], json!("not_a_backup"));
}

#[tokio::test]
async fn a_backup_from_a_newer_coordinate_is_refused_rather_than_half_read() {
    let filled = FilledHome::set_up().await;
    let mut backup = filled.alex_downloads_backup().await;
    backup["version"] = json!(2);

    let reply = filled
        .alex_sends("POST", RESTORE_PREVIEW, Some(backup))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.body["code"], json!("newer_backup"));
}

#[tokio::test]
async fn a_file_over_twenty_five_megabytes_is_refused_as_too_big() {
    let filled = FilledHome::set_up().await;
    let huge = format!("{{\"padding\":\"{}\"}}", "x".repeat(25 * 1024 * 1024 + 1));

    let reply = filled
        .home
        .alex
        .visit()
        .in_household(&filled.home.household_id)
        .send_file(RESTORE_PREVIEW, huge)
        .await;

    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn a_backup_with_a_blank_chore_name_is_refused_before_anything_is_added() {
    let filled = FilledHome::set_up().await;
    let mut backup = filled.alex_downloads_backup().await;
    backup["chores"] = json!([backup["chores"][0].clone(), {"id": "x", "title": "  ", "assignee_id": null, "cadence": "once", "minutes": 5, "starts_at": null, "done_at": null, "created_by": "x"}]);
    let new_place = filled.alex_starts_a_new_household().await;

    let reply = filled
        .alex_in(&new_place, "POST", RESTORE, Some(backup))
        .await;

    let chores = filled
        .alex_in(&new_place, "GET", "/api/chores", None)
        .await
        .body;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(chores, json!([]));
}

#[tokio::test]
async fn a_member_sending_any_file_is_told_only_owners_can_restore() {
    let filled = FilledHome::set_up().await;
    let sam = filled.sam_joins_as_member().await;

    let reply = sam
        .visit()
        .in_household(&filled.home.household_id)
        .send_file(RESTORE_PREVIEW, "not a backup".to_string())
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}
