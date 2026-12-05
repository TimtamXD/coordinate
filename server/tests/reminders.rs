mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_reminder_arrives_at_its_time_and_not_before() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.alex_reminds_sam("Take the bins out", "2026-12-05T18:00")
        .await;

    home.time_passes_to("2026-12-05 17:59").await;
    let before = home.sams_banners().len();
    home.time_passes_to("2026-12-05 18:00").await;

    assert_eq!(
        (before, home.sams_banner_texts()),
        (0, vec!["Reminder from Alex: Take the bins out".to_string()])
    );
}

#[tokio::test]
async fn a_reminder_is_sent_once_however_often_coordinate_checks() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.alex_reminds_sam("Take the bins out", "2026-12-05T18:00")
        .await;

    home.time_passes_to("2026-12-05 18:00").await;
    home.time_passes_to("2026-12-05 18:01").await;
    home.time_passes_to("2026-12-05 18:05").await;

    assert_eq!(home.sams_banners().len(), 1);
}

#[tokio::test]
async fn a_reminder_time_is_read_in_the_setters_own_time_zone() {
    let home = PingHome::set_up_at("2026-12-05 00:00").await;
    home.sam_turns_on_banners().await;
    home.as_alex(
        "PUT",
        "/api/notifications/settings",
        Some(json!({"time_zone": "Australia/Sydney"})),
    )
    .await;
    home.alex_reminds_sam("Ring the plumber", "2026-12-05T18:00")
        .await;

    home.time_passes_to("2026-12-05 06:59").await;
    let before = home.sams_banners().len();
    home.time_passes_to("2026-12-05 07:00").await;

    assert_eq!((before, home.sams_banners().len()), (0, 1));
}

#[tokio::test]
async fn a_reminder_in_the_past_asks_for_a_later_time() {
    let home = PingHome::set_up().await;

    let reply = home.alex_reminds_sam("Too late", "2026-12-04T18:00").await;

    assert_eq!(
        (reply.status, text_at(&reply.body, &["error"])),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            "That time has passed. Pick a time from now on.".to_string()
        )
    );
}

#[tokio::test]
async fn a_cancelled_reminder_is_not_sent() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    let set = home.alex_reminds_sam("Bins", "2026-12-05T18:00").await;
    let reminder_id = text_at(&set.body, &["id"]);

    home.as_alex("DELETE", &format!("/api/reminders/{reminder_id}"), None)
        .await;
    home.time_passes_to("2026-12-05 18:30").await;

    assert_eq!(home.sams_banners().len(), 0);
}

#[tokio::test]
async fn undo_brings_a_cancelled_reminder_back() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    let set = home.alex_reminds_sam("Bins", "2026-12-05T18:00").await;
    let reminder_id = text_at(&set.body, &["id"]);
    home.as_alex("DELETE", &format!("/api/reminders/{reminder_id}"), None)
        .await;

    home.as_alex(
        "POST",
        &format!("/api/reminders/{reminder_id}/restore"),
        None,
    )
    .await;
    home.time_passes_to("2026-12-05 18:00").await;

    assert_eq!(home.sams_banners().len(), 1);
}

#[tokio::test]
async fn the_person_a_reminder_is_for_can_cancel_it_too() {
    let home = PingHome::set_up().await;
    let set = home.alex_reminds_sam("Bins", "2026-12-05T18:00").await;
    let reminder_id = text_at(&set.body, &["id"]);

    let reply = home
        .as_sam("DELETE", &format!("/api/reminders/{reminder_id}"), None)
        .await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn coming_up_lists_reminders_you_set_and_ones_set_for_you() {
    let home = PingHome::set_up().await;
    home.alex_reminds_sam("Bins", "2026-12-05T18:00").await;

    let sams_list = home.as_sam("GET", "/api/reminders", None).await;

    assert_eq!(
        (
            text_at(&sams_list.body[0], &["message"]),
            text_at(&sams_list.body[0], &["set_by_name"]),
            text_at(&sams_list.body[0], &["due_at"])
        ),
        (
            "Bins".to_string(),
            "Alex".to_string(),
            "2026-12-05T18:00:00Z".to_string()
        )
    );
}

#[tokio::test]
async fn more_than_fifty_upcoming_reminders_from_one_person_is_too_many() {
    let home = PingHome::set_up().await;
    for minute in 0..50 {
        home.alex_reminds_sam("Water", &format!("2026-12-06T10:{minute:02}"))
            .await;
    }

    let reply = home.alex_reminds_sam("One more", "2026-12-06T11:00").await;

    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn a_reminder_waits_for_the_morning_during_quiet_overnight() {
    let home = PingHome::set_up_at("2026-12-05 20:00").await;
    home.sam_turns_on_banners().await;
    home.sam_changes_settings(json!({"quiet_overnight": true}))
        .await;
    home.alex_reminds_sam("Recycling", "2026-12-05T23:00").await;

    home.time_passes_to("2026-12-05 23:00").await;
    let overnight = home.sams_banners().len();
    home.time_passes_to("2026-12-06 07:00").await;

    assert_eq!((overnight, home.sams_banners().len()), (0, 1));
}

#[tokio::test]
async fn a_chore_with_a_time_reminds_the_person_doing_it_fifteen_minutes_before() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.as_alex(
        "POST",
        "/api/chores",
        Some(json!({"title": "Dishes", "assignee_id": home.sam_id, "starts_at": "2026-12-05T19:00:00"})),
    )
    .await;

    home.time_passes_to("2026-12-05 18:40").await;
    let early = home.sams_banners().len();
    home.time_passes_to("2026-12-05 18:45").await;
    home.time_passes_to("2026-12-05 18:50").await;

    assert_eq!(
        (early, home.sams_banner_texts()),
        (
            0,
            vec!["Dishes in 15 min: Your chore at 7:00 pm".to_string()]
        )
    );
}

#[tokio::test]
async fn a_chore_ticked_off_early_sends_no_reminder() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    let chore = home
        .as_alex(
            "POST",
            "/api/chores",
            Some(json!({"title": "Dishes", "assignee_id": home.sam_id, "starts_at": "2026-12-05T19:00:00"})),
        )
        .await;
    let chore_id = text_at(&chore.body, &["id"]);
    home.as_sam("POST", &format!("/api/chores/{chore_id}/done"), None)
        .await;

    home.time_passes_to("2026-12-05 18:45").await;

    assert_eq!(home.sams_banners().len(), 0);
}

#[tokio::test]
async fn chore_reminders_follow_the_persons_chosen_minutes() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.sam_changes_settings(json!({"minutes_before_chores": 60}))
        .await;
    home.as_alex(
        "POST",
        "/api/chores",
        Some(json!({"title": "Groceries", "assignee_id": home.sam_id, "starts_at": "2026-12-05T17:00:00"})),
    )
    .await;

    home.time_passes_to("2026-12-05 16:00").await;

    assert_eq!(
        home.sams_banner_texts(),
        vec!["Groceries in 1 hour: Your chore at 5:00 pm".to_string()]
    );
}

#[tokio::test]
async fn checking_for_due_reminders_needs_no_sign_in_and_reveals_nothing() {
    let home = PingHome::set_up().await;

    let reply = home
        .home
        .anonymous("GET", "/api/reminders/send-due", None)
        .await;

    assert_eq!(
        (reply.status, reply.text),
        (StatusCode::NO_CONTENT, String::new())
    );
}
