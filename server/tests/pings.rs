mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_ping_reaches_the_other_persons_phone_as_a_banner_with_who_sent_it() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;

    let reply = home
        .alex_pings_sam("Take the bins out, the truck’s on our street")
        .await;

    assert_eq!(
        (
            reply.status,
            text_at(&reply.body, &["reached"]),
            home.sams_banner_texts()
        ),
        (
            StatusCode::CREATED,
            "banner".to_string(),
            vec!["Alex: Take the bins out, the truck’s on our street".to_string()]
        )
    );
}

#[tokio::test]
async fn a_banner_is_signed_so_the_push_service_knows_it_came_from_this_coordinate() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;

    home.alex_pings_sam("Can you call me?").await;

    let headers = home.push.first_request_headers();
    let authorization = headers["authorization"].to_str().expect("text");
    assert!(authorization.starts_with("vapid t="), "{authorization}");
}

#[tokio::test]
async fn a_ping_to_someone_without_banners_is_kept_for_them_to_see_in_coordinate() {
    let home = PingHome::set_up().await;

    let reply = home.alex_pings_sam("Running late").await;
    let sams_pings = home.as_sam("GET", "/api/pings", None).await;

    assert_eq!(
        (
            text_at(&reply.body, &["reached"]),
            text_at(&sams_pings.body["for_you"][0], &["message"])
        ),
        ("in_app".to_string(), "Running late".to_string())
    );
}

#[tokio::test]
async fn nobody_can_ping_a_person_in_another_household() {
    let home = PingHome::set_up().await;
    let jo = Person::signs_up(&home.home.app, "Jo").await;
    let jos_home = jo.starts_household("Jo's flat").await;
    let jo_id = jo.member_id_in(&jos_home.id).await;

    let reply = home
        .as_alex(
            "POST",
            "/api/pings",
            Some(json!({"to": jo_id, "message": "Hello"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn you_cannot_ping_yourself_and_are_pointed_to_remind_me() {
    let home = PingHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/api/pings",
            Some(json!({"to": home.home.alex_id, "message": "Hello me"})),
        )
        .await;

    assert_eq!(
        (reply.status, text_at(&reply.body, &["error"])),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            "To remind yourself, use Remind me.".to_string()
        )
    );
}

#[tokio::test]
async fn a_ping_with_no_words_asks_for_a_few_words() {
    let home = PingHome::set_up().await;

    let reply = home.alex_pings_sam(" \u{200B} ").await;

    assert_eq!(text_at(&reply.body, &["error"]), "Write a few words first.");
}

#[tokio::test]
async fn a_ping_longer_than_140_characters_is_turned_away() {
    let home = PingHome::set_up().await;

    let reply = home.alex_pings_sam(&"a".repeat(141)).await;

    assert_eq!(text_at(&reply.body, &["error"]), "140 characters at most.");
}

#[tokio::test]
async fn a_fourth_ping_to_the_same_person_within_ten_minutes_waits_kindly() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("Bins").await;
    home.alex_pings_sam("Bins when you can?").await;
    home.alex_pings_sam("Bins please").await;

    let reply = home.alex_pings_sam("Bins!").await;

    assert_eq!(
        (reply.status, text_at(&reply.body, &["error"])),
        (
            StatusCode::TOO_MANY_REQUESTS,
            "Sam’s had a few pings in the last 10 minutes. You can send again in a few minutes, or give them a call.".to_string()
        )
    );
}

#[tokio::test]
async fn pings_to_one_person_are_allowed_again_after_ten_minutes() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("One").await;
    home.alex_pings_sam("Two").await;
    home.alex_pings_sam("Three").await;
    home.clock.move_on(chrono::Duration::minutes(11));

    let reply = home.alex_pings_sam("Four").await;

    assert_eq!(reply.status, StatusCode::CREATED);
}

#[tokio::test]
async fn turning_pings_off_keeps_them_in_coordinate_without_a_banner() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.sam_changes_settings(json!({"pings": false})).await;

    let reply = home.alex_pings_sam("Dinner's ready").await;

    assert_eq!(
        (
            text_at(&reply.body, &["reached"]),
            home.sams_banners().len()
        ),
        ("in_app".to_string(), 0)
    );
}

#[tokio::test]
async fn quiet_overnight_holds_the_banner_and_says_so() {
    let home = PingHome::set_up_at("2026-12-05 23:30").await;
    home.sam_turns_on_banners().await;
    home.sam_changes_settings(json!({"quiet_overnight": true}))
        .await;

    let reply = home.alex_pings_sam("Are you awake?").await;

    assert_eq!(
        (
            text_at(&reply.body, &["reached"]),
            home.sams_banners().len()
        ),
        ("quiet".to_string(), 0)
    );
}

#[tokio::test]
async fn got_it_clears_a_ping_from_your_list() {
    let home = PingHome::set_up().await;
    let sent = home.alex_pings_sam("Bins").await;
    let ping_id = text_at(&sent.body, &["ping", "id"]);

    let read = home
        .as_sam("POST", &format!("/api/pings/{ping_id}/read"), None)
        .await;
    let sams_pings = home.as_sam("GET", "/api/pings", None).await;

    assert_eq!(
        (read.status, sams_pings.body["for_you"].clone()),
        (StatusCode::NO_CONTENT, json!([]))
    );
}

#[tokio::test]
async fn only_the_person_pinged_can_mark_it_got() {
    let home = PingHome::set_up().await;
    let sent = home.alex_pings_sam("Bins").await;
    let ping_id = text_at(&sent.body, &["ping", "id"]);

    let reply = home
        .as_alex("POST", &format!("/api/pings/{ping_id}/read"), None)
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_phone_the_push_service_has_forgotten_stops_getting_banners() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.push.says_gone(&home.sams_phone);
    home.alex_pings_sam("First").await;

    let second = home.alex_pings_sam("Second").await;

    assert_eq!(text_at(&second.body, &["reached"]), "in_app");
}

#[tokio::test]
async fn people_who_leave_the_household_stop_getting_banners() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.as_sam("POST", "/api/household/leave", None).await;

    let reply = home.alex_pings_sam("Still there?").await;

    assert_eq!(
        (reply.status, home.sams_banners().len()),
        (StatusCode::NOT_FOUND, 0)
    );
}

#[tokio::test]
async fn people_page_shows_who_can_get_banners() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;

    let reply = home.as_alex("GET", "/api/notifications/people", None).await;

    assert_eq!(
        reply.body,
        json!([
            {"member_id": home.home.alex_id, "gets_banners": false},
            {"member_id": home.sam_id, "gets_banners": true}
        ])
    );
}
