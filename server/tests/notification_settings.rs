mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn everyone_starts_with_pings_and_reminders_on_and_quiet_overnight_off() {
    let home = PingHome::set_up().await;

    let reply = home
        .as_sam("GET", "/api/notifications/settings", None)
        .await;

    assert_eq!(
        reply.body,
        json!({"pings": true, "reminders": true, "quiet_overnight": false, "minutes_before_chores": 15, "time_zone": "UTC"})
    );
}

#[tokio::test]
async fn chore_reminder_minutes_must_be_one_of_the_offered_choices() {
    let home = PingHome::set_up().await;

    let reply = home
        .sam_changes_settings(json!({"minutes_before_chores": 7}))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn an_unknown_time_zone_is_turned_away() {
    let home = PingHome::set_up().await;

    let reply = home
        .sam_changes_settings(json!({"time_zone": "Mars/Olympus"}))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn turning_on_banners_remembers_the_phones_time_zone() {
    let home = PingHome::set_up().await;

    home.sam_turns_on_banners_in("Australia/Sydney").await;
    let reply = home
        .as_sam("GET", "/api/notifications/settings", None)
        .await;

    assert_eq!(text_at(&reply.body, &["time_zone"]), "Australia/Sydney");
}

#[tokio::test]
async fn only_real_push_services_can_receive_banners() {
    let home = PingHome::set_up().await;
    let mut subscription = home.sams_phone.subscription("UTC");
    subscription["endpoint"] = json!("http://169.254.169.254/latest/meta-data");

    let reply = home
        .as_sam("POST", "/api/notifications/devices", Some(subscription))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_scrambled_phone_key_is_turned_away() {
    let home = PingHome::set_up().await;
    let mut subscription = home.sams_phone.subscription("UTC");
    subscription["keys"]["p256dh"] = json!("not-a-key");

    let reply = home
        .as_sam("POST", "/api/notifications/devices", Some(subscription))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn turning_off_banners_on_a_phone_stops_them() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;

    home.as_sam(
        "POST",
        "/api/notifications/devices/forget",
        Some(json!({"endpoint": home.sams_phone.endpoint})),
    )
    .await;
    let reply = home.alex_pings_sam("Hello").await;

    assert_eq!(text_at(&reply.body, &["reached"]), "in_app");
}

#[tokio::test]
async fn a_test_banner_goes_to_your_own_phones() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;

    let reply = home
        .as_sam("POST", "/api/notifications/devices/test", None)
        .await;

    assert_eq!(
        (text_at(&reply.body, &["reached"]), home.sams_banner_texts()),
        (
            "banner".to_string(),
            vec!["Coordinate: Banners work on this device.".to_string()]
        )
    );
}

#[tokio::test]
async fn the_browser_gets_the_same_public_push_key_every_time() {
    let home = PingHome::set_up().await;

    let first = home
        .as_sam("GET", "/api/notifications/push-key", None)
        .await;
    let second = home
        .as_alex("GET", "/api/notifications/push-key", None)
        .await;
    let key = text_at(&first.body, &["public_key"]);

    assert_eq!((key.len(), first.body.clone()), (87, second.body));
}
