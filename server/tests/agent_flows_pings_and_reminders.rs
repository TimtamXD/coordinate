mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_ping_someone_by_name() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;

    let answer = home
        .alex_agent_uses(
            "ping_someone",
            json!({"person": "Sam", "message": "Take the bins out now"}),
        )
        .await;

    assert_eq!(
        (
            answer.is_error,
            answer.field(&["reached"]),
            home.sams_banner_texts()
        ),
        (
            false,
            "banner".to_string(),
            vec!["Alex: Take the bins out now".to_string()]
        )
    );
}

#[tokio::test]
async fn an_agents_pings_count_towards_its_persons_limit() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("One").await;
    home.alex_pings_sam("Two").await;
    home.alex_pings_sam("Three").await;

    let answer = home
        .alex_agent_uses("ping_someone", json!({"person": "Sam", "message": "Four"}))
        .await;

    assert!(answer.is_error, "{}", answer.text);
}

#[tokio::test]
async fn an_agent_can_read_pings_and_mark_one_got() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("Call me").await;
    let listed = home.sam_agent_uses("list_pings", json!({})).await;
    let ping_id = text_at(&listed.json()["for_you"][0], &["id"]);

    home.sam_agent_uses("mark_ping_read", json!({"ping_id": ping_id}))
        .await;
    let afterwards = home.sam_agent_uses("list_pings", json!({})).await;

    assert_eq!(afterwards.json()["for_you"], json!([]));
}

#[tokio::test]
async fn an_agent_can_set_list_and_cancel_a_reminder() {
    let home = PingHome::set_up().await;
    let set = home
        .alex_agent_uses(
            "set_reminder",
            json!({"person": "Sam", "message": "Take the bins out", "at": "2026-12-05T18:00"}),
        )
        .await;
    let listed = home.alex_agent_uses("list_reminders", json!({})).await;

    home.alex_agent_uses(
        "cancel_reminder",
        json!({"reminder_id": set.field(&["id"])}),
    )
    .await;
    let afterwards = home.alex_agent_uses("list_reminders", json!({})).await;

    assert_eq!(
        (text_at(&listed.json()[0], &["for_name"]), afterwards.json()),
        ("Sam".to_string(), json!([]))
    );
}

#[tokio::test]
async fn an_agent_reminding_its_own_person_needs_no_name() {
    let home = PingHome::set_up().await;

    let set = home
        .alex_agent_uses(
            "set_reminder",
            json!({"message": "Ring Mum back", "at": "2026-12-06T10:00"}),
        )
        .await;

    assert_eq!(set.field(&["for_name"]), "Alex");
}

#[tokio::test]
async fn an_agent_can_bring_back_a_cancelled_reminder() {
    let home = PingHome::set_up().await;
    let set = home
        .alex_agent_uses(
            "set_reminder",
            json!({"message": "Ring Mum back", "at": "2026-12-06T10:00"}),
        )
        .await;
    home.alex_agent_uses(
        "cancel_reminder",
        json!({"reminder_id": set.field(&["id"])}),
    )
    .await;

    home.alex_agent_uses(
        "restore_reminder",
        json!({"reminder_id": set.field(&["id"])}),
    )
    .await;
    let listed = home.alex_agent_uses("list_reminders", json!({})).await;

    assert_eq!(listed.json().as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn an_agent_can_read_and_change_its_persons_notification_settings() {
    let home = PingHome::set_up().await;

    home.sam_agent_uses(
        "change_notification_settings",
        json!({"quiet_overnight": true, "minutes_before_chores": 30}),
    )
    .await;
    let settings = home
        .sam_agent_uses("notification_settings", json!({}))
        .await;

    assert_eq!(
        (
            settings.json()["quiet_overnight"].clone(),
            settings.json()["minutes_before_chores"].clone()
        ),
        (json!(true), json!(30))
    );
}
