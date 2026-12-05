mod support;

use axum::http::StatusCode;
use chrono::Duration;
use serde_json::json;
use support::*;

async fn invite_link_of(person: &Person, household_id: &str) -> Reply {
    person
        .in_household(household_id, "POST", "/api/household/invite-link", None)
        .await
}

async fn invite_token(home: &TestHome) -> String {
    text_at(
        &invite_link_of(&home.alex, &home.household_id).await.body,
        &["token"],
    )
}

async fn opens(app: &axum::Router, token: &str) -> Reply {
    Visit::new(app)
        .send("GET", &format!("/api/invites/{token}"), None)
        .await
}

#[tokio::test]
async fn the_owner_gets_one_invite_link_that_stays_the_same_until_it_runs_out() {
    let home = TestHome::set_up().await;

    let first = invite_link_of(&home.alex, &home.household_id).await;
    let again = invite_link_of(&home.alex, &home.household_id).await;

    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(text_at(&first.body, &["token"]).len(), 32);
    assert_eq!(first.body["token"], again.body["token"]);
}

#[tokio::test]
async fn opening_the_link_shows_the_household_who_sent_it_and_how_many_people_are_in_it() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;

    let preview = opens(&home.app, &token).await;

    assert_eq!(
        preview.body,
        json!({"household_name": "Our place", "invited_by": "Alex", "people": 1})
    );
}

#[tokio::test]
async fn the_link_page_is_never_cached_and_never_passed_on_to_other_sites() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;

    let preview = opens(&home.app, &token).await;

    assert_eq!(preview.cache_control.as_deref(), Some("no-store"));
    assert_eq!(preview.referrer_policy.as_deref(), Some("no-referrer"));
}

#[tokio::test]
async fn someone_with_the_link_joins_as_a_member_with_one_tap() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let joined = sam.joins_with(&token).await;
    let me = sam
        .in_household(&home.household_id, "GET", "/api/members/me", None)
        .await;

    assert_eq!(joined.status, StatusCode::OK);
    assert_eq!(me.body["role"], json!("member"));
}

#[tokio::test]
async fn pasting_the_whole_link_works_as_well_as_the_code_part() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let joined = sam
        .joins_with(&format!("https://coordinate.example/i/{token}"))
        .await;

    assert_eq!(joined.status, StatusCode::OK);
}

#[tokio::test]
async fn only_owners_can_make_an_invite_link() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;
    sam.joins_with(&home.join_code).await;

    let refused = invite_link_of(&sam, &home.household_id).await;

    assert_eq!(refused.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_stopped_link_no_longer_opens_or_joins_and_the_next_one_is_different() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let stopped = home
        .alex
        .in_household(
            &home.household_id,
            "DELETE",
            "/api/household/invite-link",
            None,
        )
        .await;

    assert_eq!(stopped.status, StatusCode::NO_CONTENT);
    assert_eq!(opens(&home.app, &token).await.status, StatusCode::NOT_FOUND);
    assert_eq!(sam.joins_with(&token).await.status, StatusCode::NOT_FOUND);
    assert_ne!(invite_token(&home).await, token);
}

#[tokio::test]
async fn a_link_runs_out_after_seven_days_and_asking_again_gives_a_new_one() {
    let clock = MovableClock::at("2026-12-05 09:00");
    let home = TestHome::set_up_on(app_with_clock(&clock).await).await;
    let token = invite_token(&home).await;

    clock.move_on(Duration::days(7) + Duration::minutes(1));

    assert_eq!(opens(&home.app, &token).await.status, StatusCode::NOT_FOUND);
    assert_ne!(invite_token(&home).await, token);
}

#[tokio::test]
async fn a_wrong_link_looks_exactly_like_a_stopped_one() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;
    home.alex
        .in_household(
            &home.household_id,
            "DELETE",
            "/api/household/invite-link",
            None,
        )
        .await;

    let stopped = opens(&home.app, &token).await;
    let made_up = opens(&home.app, "0123456789abcdef0123456789abcdef").await;

    assert_eq!(
        (stopped.status, stopped.body),
        (made_up.status, made_up.body)
    );
}

#[tokio::test]
async fn guessing_invite_links_is_paused_after_ten_wrong_ones() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;
    for guess in 0..10 {
        opens(&home.app, &format!("{guess:032}")).await;
    }

    let real_one = opens(&home.app, &token).await;

    assert_eq!(real_one.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn a_household_with_a_live_invite_link_can_still_be_deleted() {
    let home = TestHome::set_up().await;
    invite_token(&home).await;

    let deleted = home
        .alex
        .in_household(
            &home.household_id,
            "DELETE",
            "/api/household",
            Some(json!({"name": "Our place"})),
        )
        .await;

    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn opening_a_link_to_a_household_you_are_already_in_just_opens_it() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;

    let joined = home.alex.joins_with(&token).await;

    assert_eq!(joined.status, StatusCode::OK);
    assert_eq!(joined.body["household"]["name"], json!("Our place"));
}
