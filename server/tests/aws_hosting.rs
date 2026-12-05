mod support;

use axum::http::StatusCode;
use coordinate::billing::stripe::Billing;
use coordinate::launch::aws::{aws_app_at, aws_app_with};
use serde_json::json;
use support::*;

async fn hosted_on_aws() -> (CloudDatabase, axum::Router) {
    let database = CloudDatabase::empty().await;
    let app = database.function_starts_on_aws().await;
    (database, app)
}

fn sign_up_details(name: &str) -> Option<serde_json::Value> {
    Some(json!({"name": name, "email": email_for(name), "password": PASSWORD}))
}

#[tokio::test]
async fn a_visit_through_cloudfront_reaches_coordinate() {
    let (_database, app) = hosted_on_aws().await;

    let status = Visit::new(&app)
        .through_cloudfront_from(SYDNEY_HOME)
        .send("GET", "/api/status", None)
        .await;

    assert_eq!(status.status, StatusCode::OK, "{}", status.text);
}

#[tokio::test]
async fn a_visit_straight_to_the_function_address_is_turned_away() {
    let (_database, app) = hosted_on_aws().await;

    let status = Visit::new(&app)
        .straight_to_the_function()
        .send("GET", "/api/status", None)
        .await;

    assert_eq!(status.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_visit_with_a_guessed_hand_off_is_turned_away() {
    let (_database, app) = hosted_on_aws().await;

    let status = Visit::new(&app)
        .straight_to_the_function()
        .with_header("x-coordinate-cloudfront", "a-guess")
        .with_header("x-coordinate-host", HOSTED_WEB_ADDRESS)
        .send("GET", "/api/status", None)
        .await;

    assert_eq!(status.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn ai_apps_are_given_the_web_address_people_use_not_the_function_address() {
    let (_database, app) = hosted_on_aws().await;

    let resource = Visit::new(&app)
        .through_cloudfront_from(SYDNEY_HOME)
        .send("GET", "/.well-known/oauth-protected-resource/mcp", None)
        .await
        .body;

    assert_eq!(resource["resource"], "https://coordinate.app/mcp");
}

#[tokio::test]
async fn a_visitor_cannot_dodge_the_sign_up_limit_by_claiming_another_address() {
    let (_database, app) = hosted_on_aws().await;
    for name in ["Alex", "Sam", "Jo", "Kim", "Lee"] {
        Visit::new(&app)
            .through_cloudfront_from(SYDNEY_HOME)
            .with_header("x-real-ip", &format!("10.0.0.{}", name.len()))
            .send("POST", "/api/account/sign-up", sign_up_details(name))
            .await;
    }

    let sixth = Visit::new(&app)
        .through_cloudfront_from(SYDNEY_HOME)
        .with_header("x-real-ip", "10.9.9.9")
        .send("POST", "/api/account/sign-up", sign_up_details("Max"))
        .await;

    assert_eq!(
        sixth.status,
        StatusCode::TOO_MANY_REQUESTS,
        "{}",
        sixth.text
    );
}

#[tokio::test]
async fn people_at_different_homes_each_get_their_own_sign_up_allowance() {
    let (_database, app) = hosted_on_aws().await;
    for name in ["Alex", "Sam", "Jo", "Kim", "Lee"] {
        Visit::new(&app)
            .through_cloudfront_from(SYDNEY_HOME)
            .send("POST", "/api/account/sign-up", sign_up_details(name))
            .await;
    }

    let from_melbourne = Visit::new(&app)
        .through_cloudfront_from(MELBOURNE_HOME)
        .send("POST", "/api/account/sign-up", sign_up_details("Max"))
        .await;

    assert_eq!(
        from_melbourne.status,
        StatusCode::CREATED,
        "{}",
        from_melbourne.text
    );
}

#[tokio::test]
async fn the_function_will_not_start_without_a_hand_off_secret() {
    let database = CloudDatabase::empty().await;

    let started = aws_app_at(&database.location, "").await;

    assert!(started.is_err());
}

#[tokio::test]
async fn hosted_coordinate_with_stripe_settings_turns_billing_on() {
    let database = CloudDatabase::empty().await;
    let billing = Billing::new(
        billing_settings(),
        std::sync::Arc::new(FakeStripe::default()),
    );
    let app = aws_app_with(&database.location, CLOUDFRONT_HAND_OFF, Some(billing))
        .await
        .expect("the AWS function starts");
    let through_cloudfront = || Visit::new(&app).through_cloudfront_from(SYDNEY_HOME);
    let signed_up = through_cloudfront()
        .send("POST", "/api/account/sign-up", sign_up_details("Alex"))
        .await;
    let session = signed_up.session.expect("session");
    let household = through_cloudfront()
        .with_session(&session)
        .send(
            "POST",
            "/api/households",
            Some(json!({"name": "Our place"})),
        )
        .await;

    let plan = through_cloudfront()
        .with_session(&session)
        .in_household(&text_at(&household.body, &["household", "id"]))
        .send("GET", "/api/billing", None)
        .await;

    assert_eq!(plan.body["billing"], json!("on"));
}
