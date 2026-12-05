mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::{TestHome, fresh_app, send};

#[tokio::test]
async fn a_new_install_says_it_is_not_set_up_yet() {
    let app = fresh_app().await;

    let reply = send(&app, "GET", "/api/status", None, None).await;

    assert_eq!(reply.body["is_set_up"], json!(false));
}

#[tokio::test]
async fn setting_up_names_the_home_and_gives_the_first_person_a_key() {
    let home = TestHome::set_up().await;

    let reply = home.anonymous("GET", "/api/status", None).await;

    assert_eq!(
        (
            reply.body["is_set_up"].clone(),
            reply.body["home_name"].clone()
        ),
        (json!(true), json!("Our place"))
    );
}

#[tokio::test]
async fn a_home_cannot_be_set_up_twice() {
    let home = TestHome::set_up().await;

    let reply = home
        .anonymous(
            "POST",
            "/api/setup",
            Some(json!({"home_name": "Hijack", "your_name": "Mallory"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn setup_needs_a_name_for_the_first_person() {
    let app = fresh_app().await;

    let reply = send(
        &app,
        "POST",
        "/api/setup",
        None,
        Some(json!({"home_name": "Our place", "your_name": "  "})),
    )
    .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn household_data_needs_a_key() {
    let home = TestHome::set_up().await;

    let reply = home.anonymous("GET", "/api/chores", None).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_wrong_key_is_turned_away() {
    let home = TestHome::set_up().await;

    let reply = home
        .with_key("not-a-real-key", "GET", "/api/chores", None)
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn alex_can_invite_sam_and_sam_gets_a_working_key() {
    let home = TestHome::set_up().await;
    let (_sam_id, sam_key) = home.invite_sam().await;

    let reply = home
        .with_key(&sam_key, "GET", "/api/members/me", None)
        .await;

    assert_eq!(reply.body["name"], json!("Sam"));
}

#[tokio::test]
async fn each_person_gets_their_own_colour() {
    let home = TestHome::set_up().await;
    home.invite_sam().await;

    let reply = home.as_alex("GET", "/api/members", None).await;

    assert_ne!(reply.body[0]["colour"], reply.body[1]["colour"]);
}

#[tokio::test]
async fn the_member_list_never_shows_anyones_key() {
    let home = TestHome::set_up().await;

    let reply = home.as_alex("GET", "/api/members", None).await;

    assert!(!reply.text.contains(&home.alex_key));
}

#[tokio::test]
async fn a_new_key_stops_the_old_one_working() {
    let home = TestHome::set_up().await;
    let fresh = home.as_alex("POST", "/api/members/me/key", None).await;

    let with_old_key = home.as_alex("GET", "/api/members/me", None).await;
    let with_new_key = home
        .with_key(
            fresh.body["key"].as_str().expect("new key"),
            "GET",
            "/api/members/me",
            None,
        )
        .await;

    assert_eq!(
        (with_old_key.status, with_new_key.status),
        (StatusCode::UNAUTHORIZED, StatusCode::OK)
    );
}

#[tokio::test]
async fn agent_sign_in_discovery_paths_are_not_found_rather_than_the_dashboard() {
    let home = TestHome::set_up().await;

    let reply = home
        .anonymous("GET", "/.well-known/oauth-protected-resource", None)
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_status_says_there_is_no_tunnel_when_coordinate_starts_without_one() {
    let home = TestHome::set_up().await;

    let reply = home.anonymous("GET", "/api/status", None).await;

    assert_eq!(reply.body["tunnel"], json!({"state": "off"}));
}

async fn household_for_tunnel_tests() -> coordinate::household::Household {
    coordinate::household::Household::new(
        coordinate::platform::database::Database::in_memory()
            .await
            .expect("database"),
        coordinate::platform::clock::FixedClock::at(support::moment(support::SATURDAY_MORNING)),
    )
}

async fn tunnel_in_status(household: &coordinate::household::Household) -> serde_json::Value {
    serde_json::to_value(household.home_status().await.expect("status")).expect("json")["tunnel"]
        .clone()
}

#[tokio::test]
async fn the_status_says_the_tunnel_is_opening_until_its_address_is_known() {
    let household = household_for_tunnel_tests().await;

    household.tunnel_opening();

    assert_eq!(
        tunnel_in_status(&household).await,
        json!({"state": "opening"})
    );
}

#[tokio::test]
async fn the_status_shows_the_tunnel_address_once_it_is_known() {
    let household = household_for_tunnel_tests().await;
    household.tunnel_opening();

    household.set_public_address("https://quiet-river-1234.trycloudflare.com".into());

    assert_eq!(
        tunnel_in_status(&household).await,
        json!({"state": "ready", "address": "https://quiet-river-1234.trycloudflare.com"})
    );
}

#[tokio::test]
async fn the_status_says_the_tunnel_stopped_and_forgets_its_address_when_cloudflared_quits() {
    let household = household_for_tunnel_tests().await;
    household.set_public_address("https://quiet-river-1234.trycloudflare.com".into());

    household.tunnel_stopped();

    assert_eq!(
        tunnel_in_status(&household).await,
        json!({"state": "stopped"})
    );
}

#[tokio::test]
async fn a_home_cannot_be_set_up_from_the_internet_through_the_tunnel() {
    let app = fresh_app().await;
    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/setup")
        .header("content-type", "application/json")
        .header("cf-connecting-ip", "203.0.113.7")
        .body(axum::body::Body::from(
            json!({"home_name": "Hijack", "your_name": "Mallory"}).to_string(),
        ))
        .expect("request");

    let response = tower::ServiceExt::oneshot(app, request)
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
