mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn an_owner_downloads_the_whole_household_as_one_backup_file() {
    let filled = FilledHome::set_up().await;

    let backup = filled.alex_downloads_backup().await;

    assert_eq!(backup["format"], json!("coordinate-backup"));
    assert_eq!(backup["version"], json!(1));
    assert_eq!(backup["household"]["name"], json!("Our place"));
    assert_eq!(names_in(&backup["chores"]), vec!["Take the bins out"]);
    assert_eq!(names_in(&backup["fridge_and_house"]), vec!["Milk"]);
    assert_eq!(names_in(&backup["shopping"]), vec!["Bread"]);
    assert_eq!(backup["notes"][0]["summary"], json!("Alex does the bins"));
    assert_eq!(names_in(&backup["people"]), vec!["Alex"]);
}

#[tokio::test]
async fn the_backup_arrives_as_a_dated_file_that_browsers_do_not_keep() {
    let filled = FilledHome::set_up().await;

    let reply = filled.alex_sends("GET", BACKUP, None).await;

    let disposition = reply.content_disposition.unwrap_or_default();
    assert!(
        disposition.starts_with("attachment; filename=\"coordinate-our-place-"),
        "{disposition}"
    );
    assert!(disposition.ends_with(".json\""), "{disposition}");
    assert_eq!(reply.cache_control.as_deref(), Some("no-store"));
}

#[tokio::test]
async fn the_backup_never_holds_passwords_keys_emails_or_calendar_links() {
    let filled = FilledHome::set_up().await;

    let reply = filled.alex_sends("GET", BACKUP, None).await;

    assert_eq!(reply.status, StatusCode::OK);
    let alex_email = email_for("Alex");
    assert!(!reply.text.contains(&alex_email));
    assert!(!reply.text.contains(&filled.home.alex_key));
    for secret_word in [
        "password", "key_hash", "recovery", "calendar", "session", "token",
    ] {
        assert!(
            !reply.text.contains(secret_word),
            "backup mentions {secret_word}"
        );
    }
}

#[tokio::test]
async fn a_member_cannot_download_a_backup() {
    let filled = FilledHome::set_up().await;
    let sam = filled.sam_joins_as_member().await;

    let reply = sam
        .in_household(&filled.home.household_id, "GET", BACKUP, None)
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn downloading_a_backup_records_when_and_by_whom_for_everyone_to_see() {
    let filled = FilledHome::set_up().await;
    let sam = filled.sam_joins_as_member().await;
    let before = sam
        .in_household(&filled.home.household_id, "GET", BACKUP_STATUS, None)
        .await;

    filled.alex_downloads_backup().await;
    let after = sam
        .in_household(&filled.home.household_id, "GET", BACKUP_STATUS, None)
        .await;

    assert_eq!(before.body["last_backup_at"], json!(null));
    assert!(after.body["last_backup_at"].is_string());
    assert_eq!(after.body["downloaded_by"], json!("Alex"));
}

#[tokio::test]
async fn an_owner_downloads_the_fridge_as_a_spreadsheet() {
    let filled = FilledHome::set_up().await;

    let reply = filled
        .alex_sends("GET", &spreadsheet("fridge-and-house"), None)
        .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        reply
            .content_type
            .unwrap_or_default()
            .starts_with("text/csv")
    );
    let first_line = reply.text.lines().next().unwrap_or_default();
    assert_eq!(
        first_line,
        "\u{feff}Name,Place,Amount,Unit,Use by,Running low at,Added by"
    );
    assert!(
        reply.text.contains("Milk,fridge,2,L,,,Alex"),
        "{}",
        reply.text
    );
}

#[tokio::test]
async fn the_chores_spreadsheet_names_who_each_chore_is_for() {
    let filled = FilledHome::set_up().await;

    let reply = filled.alex_sends("GET", &spreadsheet("chores"), None).await;

    assert!(
        reply
            .text
            .contains("Take the bins out,Alex,weekly,10,2026-12-07 19:00,"),
        "{}",
        reply.text
    );
}

#[tokio::test]
async fn a_spreadsheet_cell_that_looks_like_a_formula_cannot_run_in_excel() {
    let filled = FilledHome::set_up().await;
    filled
        .alex_sends(
            "POST",
            "/api/shopping",
            Some(json!({"name": "=HYPERLINK(\"http://evil\")"})),
        )
        .await;

    let reply = filled
        .alex_sends("GET", &spreadsheet("shopping"), None)
        .await;

    assert!(
        reply.text.contains("\"'=HYPERLINK(\"\"http://evil\"\")\""),
        "{}",
        reply.text
    );
}

#[tokio::test]
async fn asking_for_a_list_that_does_not_exist_is_refused() {
    let filled = FilledHome::set_up().await;

    let reply = filled
        .alex_sends("GET", &spreadsheet("passwords"), None)
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_member_cannot_download_a_spreadsheet() {
    let filled = FilledHome::set_up().await;
    let sam = filled.sam_joins_as_member().await;

    let reply = sam
        .in_household(
            &filled.home.household_id,
            "GET",
            &spreadsheet("chores"),
            None,
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}
