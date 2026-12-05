mod support;

use serde_json::{Value, json};
use support::*;

async fn sams_inbox(home: &PingHome) -> Value {
    home.as_sam("GET", "/api/notifications/inbox", None)
        .await
        .body
}

fn titles(inbox: &Value) -> Vec<String> {
    inbox["items"]
        .as_array()
        .expect("inbox items")
        .iter()
        .map(|item| {
            format!(
                "{}: {}",
                text_at(item, &["kind"]),
                text_at(item, &["title"])
            )
        })
        .collect()
}

async fn sam_has_a_ping_a_reminder_and_a_chore_reminder(home: &PingHome) {
    home.alex_reminds_sam("Ring Mum back", "2026-12-05T10:00")
        .await;
    home.as_alex(
        "POST",
        "/api/chores",
        Some(json!({"title": "Dishes", "assignee_id": home.sam_id, "starts_at": "2026-12-05T19:00:00"})),
    )
    .await;
    home.time_passes_to("2026-12-05 10:00").await;
    home.clock_reaches("2026-12-05 18:12");
    home.alex_pings_sam("Take the bins out").await;
    home.time_passes_to("2026-12-05 18:45").await;
}

#[tokio::test]
async fn the_inbox_lists_pings_reminders_and_chore_reminders_newest_first() {
    let home = PingHome::set_up().await;
    sam_has_a_ping_a_reminder_and_a_chore_reminder(&home).await;

    let inbox = sams_inbox(&home).await;

    assert_eq!(
        titles(&inbox),
        vec![
            "chore: Dishes",
            "ping: Take the bins out",
            "reminder: Ring Mum back"
        ]
    );
}

#[tokio::test]
async fn the_inbox_says_who_each_notification_came_from() {
    let home = PingHome::set_up().await;
    sam_has_a_ping_a_reminder_and_a_chore_reminder(&home).await;

    let inbox = sams_inbox(&home).await;

    assert_eq!(
        (
            text_at(&inbox["items"][1], &["from_name"]),
            text_at(&inbox["items"][2], &["from_name"]),
            text_at(&inbox["items"][0], &["starts_at"]),
        ),
        (
            "Alex".to_string(),
            "Alex".to_string(),
            "2026-12-05T19:00:00".to_string()
        )
    );
}

#[tokio::test]
async fn reminders_still_to_come_or_cancelled_stay_out_of_the_inbox() {
    let home = PingHome::set_up().await;
    home.alex_reminds_sam("Later today", "2026-12-05T20:00")
        .await;
    let cancelled = home
        .alex_reminds_sam("Never mind", "2026-12-05T10:00")
        .await;
    let reminder_id = text_at(&cancelled.body, &["id"]);
    home.as_alex("DELETE", &format!("/api/reminders/{reminder_id}"), None)
        .await;

    home.time_passes_to("2026-12-05 10:30").await;

    assert_eq!(titles(&sams_inbox(&home).await), Vec::<String>::new());
}

#[tokio::test]
async fn nobody_sees_anyone_elses_inbox() {
    let home = PingHome::set_up().await;
    sam_has_a_ping_a_reminder_and_a_chore_reminder(&home).await;

    let alexs = home
        .as_alex("GET", "/api/notifications/inbox", None)
        .await
        .body;

    assert_eq!(titles(&alexs), Vec::<String>::new());
}

#[tokio::test]
async fn the_bell_counts_what_is_new_since_you_last_looked() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("First").await;
    home.as_sam("POST", "/api/notifications/inbox/seen", None)
        .await;
    home.clock_reaches("2026-12-05 09:05");
    home.alex_pings_sam("Second").await;

    let inbox = sams_inbox(&home).await;

    assert_eq!(
        (
            inbox["new_count"].clone(),
            inbox["items"][0]["is_new"].clone(),
            inbox["items"][1]["is_new"].clone()
        ),
        (json!(1), json!(true), json!(false))
    );
}

#[tokio::test]
async fn opening_the_inbox_also_clears_pings_from_today() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("Take the bins out").await;

    home.as_sam("POST", "/api/notifications/inbox/seen", None)
        .await;
    let pings = home.as_sam("GET", "/api/pings", None).await.body;

    assert_eq!(
        (
            pings["for_you"].clone(),
            sams_inbox(&home).await["new_count"].clone()
        ),
        (json!([]), json!(0))
    );
}

#[tokio::test]
async fn a_chore_removed_after_its_reminder_leaves_the_rest_of_the_inbox_working() {
    let home = PingHome::set_up().await;
    let chore = home
        .as_alex(
            "POST",
            "/api/chores",
            Some(json!({"title": "Dishes", "assignee_id": home.sam_id, "starts_at": "2026-12-05T19:00:00"})),
        )
        .await;
    home.time_passes_to("2026-12-05 18:45").await;
    let chore_id = text_at(&chore.body, &["id"]);
    home.as_alex("DELETE", &format!("/api/chores/{chore_id}"), None)
        .await;
    home.alex_pings_sam("Still here").await;

    assert_eq!(titles(&sams_inbox(&home).await), vec!["ping: Still here"]);
}

#[tokio::test]
async fn a_ping_that_arrives_after_you_opened_the_inbox_stays_new() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("First").await;
    let shown = sams_inbox(&home).await;
    home.clock_reaches("2026-12-05 08:05");
    home.alex_pings_sam("Second").await;

    home.as_sam(
        "POST",
        "/api/notifications/inbox/seen",
        Some(json!({"up_to": shown["items"][0]["at"]})),
    )
    .await;
    let pings = home.as_sam("GET", "/api/pings", None).await.body;

    assert_eq!(
        (
            sams_inbox(&home).await["new_count"].clone(),
            text_at(&pings["for_you"][0], &["message"])
        ),
        (json!(1), "Second".to_string())
    );
}
