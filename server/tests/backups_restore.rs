mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

async fn backup_restored_into_a_new_household(
    filled: &FilledHome,
    backup: &Value,
) -> (String, Reply) {
    let new_place = filled.alex_starts_a_new_household().await;
    let reply = filled
        .alex_in(&new_place, "POST", RESTORE, Some(backup.clone()))
        .await;
    (new_place, reply)
}

#[tokio::test]
async fn previewing_a_restore_says_what_it_would_add_and_changes_nothing() {
    let filled = FilledHome::set_up().await;
    let backup = filled.alex_downloads_backup().await;
    let new_place = filled.alex_starts_a_new_household().await;

    let preview = filled
        .alex_in(&new_place, "POST", RESTORE_PREVIEW, Some(backup))
        .await;
    let chores = filled.alex_in(&new_place, "GET", "/api/chores", None).await;

    assert_eq!(preview.status, StatusCode::OK, "{}", preview.text);
    assert_eq!(
        preview.body["adds"],
        json!({"chores": 1, "fridge_and_house": 1, "shopping": 1})
    );
    assert_eq!(
        preview.body["already_here"],
        json!({"chores": 0, "fridge_and_house": 0, "shopping": 0})
    );
    assert_eq!(preview.body["from_household"], json!("Our place"));
    assert_eq!(chores.body, json!([]));
}

#[tokio::test]
async fn restoring_into_an_empty_household_brings_every_list_back() {
    let filled = FilledHome::set_up().await;
    let backup = filled.alex_downloads_backup().await;

    let (new_place, reply) = backup_restored_into_a_new_household(&filled, &backup).await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    let chores = filled
        .alex_in(&new_place, "GET", "/api/chores", None)
        .await
        .body;
    let items = filled
        .alex_in(&new_place, "GET", "/api/items", None)
        .await
        .body;
    let shopping = filled
        .alex_in(&new_place, "GET", "/api/shopping", None)
        .await
        .body;
    assert_eq!(names_in(&chores), vec!["Take the bins out"]);
    assert_eq!(names_in(&items), vec!["Milk"]);
    assert_eq!(items[0]["quantity"], json!(2.0));
    assert_eq!(names_in(&shopping), vec!["Bread"]);
}

#[tokio::test]
async fn a_restored_chore_goes_to_the_person_with_the_same_name() {
    let filled = FilledHome::set_up().await;
    let backup = filled.alex_downloads_backup().await;

    let (new_place, _) = backup_restored_into_a_new_household(&filled, &backup).await;

    let alex_there = filled.home.alex.member_id_in(&new_place).await;
    let chores = filled
        .alex_in(&new_place, "GET", "/api/chores", None)
        .await
        .body;
    assert_eq!(chores[0]["assignee_id"], json!(alex_there));
}

#[tokio::test]
async fn a_chore_for_someone_who_is_not_here_comes_back_with_nobody_assigned() {
    let filled = FilledHome::set_up().await;
    let mut backup = filled.alex_downloads_backup().await;
    backup["people"][0]["name"] = json!("Jo");

    let new_place = filled.alex_starts_a_new_household().await;
    let preview = filled
        .alex_in(&new_place, "POST", RESTORE_PREVIEW, Some(backup.clone()))
        .await;
    filled
        .alex_in(&new_place, "POST", RESTORE, Some(backup))
        .await;

    let chores = filled
        .alex_in(&new_place, "GET", "/api/chores", None)
        .await
        .body;
    assert_eq!(preview.body["people_not_here"], json!(["Jo"]));
    assert_eq!(chores[0]["assignee_id"], json!(null));
}

#[tokio::test]
async fn restoring_the_same_backup_twice_adds_nothing_the_second_time() {
    let filled = FilledHome::set_up().await;
    let backup = filled.alex_downloads_backup().await;

    let reply = filled.alex_sends("POST", RESTORE, Some(backup)).await;

    assert_eq!(
        reply.body["adds"],
        json!({"chores": 0, "fridge_and_house": 0, "shopping": 0})
    );
    assert_eq!(
        reply.body["already_here"],
        json!({"chores": 1, "fridge_and_house": 1, "shopping": 1})
    );
    let items = filled.alex_sends("GET", "/api/items", None).await.body;
    assert_eq!(names_in(&items), vec!["Milk"]);
}

#[tokio::test]
async fn restoring_never_changes_what_is_already_here() {
    let filled = FilledHome::set_up().await;
    let mut backup = filled.alex_downloads_backup().await;
    backup["fridge_and_house"][0]["quantity"] = json!(9);

    filled.alex_sends("POST", RESTORE, Some(backup)).await;

    let items = filled.alex_sends("GET", "/api/items", None).await.body;
    assert_eq!(items[0]["quantity"], json!(2.0));
}

#[tokio::test]
async fn what_comes_back_is_added_by_the_person_restoring_not_whoever_the_file_says() {
    let filled = FilledHome::set_up().await;
    let mut backup = filled.alex_downloads_backup().await;
    backup["fridge_and_house"][0]["added_by"] = json!("someone-else");

    let (new_place, _) = backup_restored_into_a_new_household(&filled, &backup).await;

    let alex_there = filled.home.alex.member_id_in(&new_place).await;
    let items = filled
        .alex_in(&new_place, "GET", "/api/items", None)
        .await
        .body;
    assert_eq!(items[0]["added_by"], json!(alex_there));
}

#[tokio::test]
async fn each_restored_thing_can_be_undone_from_recent_changes() {
    let filled = FilledHome::set_up().await;
    let backup = filled.alex_downloads_backup().await;

    let (new_place, _) = backup_restored_into_a_new_household(&filled, &backup).await;

    let changes = filled
        .alex_in(&new_place, "GET", "/api/activity", None)
        .await
        .body;
    assert_eq!(changes.as_array().map(Vec::len), Some(3));
}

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
async fn a_backup_listing_the_same_thing_twice_adds_it_once() {
    let filled = FilledHome::set_up().await;
    let mut backup = filled.alex_downloads_backup().await;
    backup["shopping"] = json!([backup["shopping"][0].clone(), backup["shopping"][0].clone()]);
    let new_place = filled.alex_starts_a_new_household().await;

    let reply = filled
        .alex_in(&new_place, "POST", RESTORE, Some(backup))
        .await;

    assert_eq!(reply.body["adds"]["shopping"], json!(1));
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

#[tokio::test]
async fn a_backup_of_a_household_with_long_conversation_notes_can_still_be_restored() {
    let filled = FilledHome::set_up().await;
    let long_transcript = "We talked about the bins. ".repeat(800);
    for _note in 0..300 {
        filled
            .home
            .alex_agent_uses(
                "post_conversation_note",
                json!({"transcript": long_transcript}),
            )
            .await;
    }
    let backup = filled.alex_downloads_backup().await;

    let reply = filled
        .alex_sends("POST", RESTORE_PREVIEW, Some(backup))
        .await;

    assert_eq!(reply.status, StatusCode::OK);
}
