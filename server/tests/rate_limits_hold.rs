mod support;

use axum::Router;
use axum::http::StatusCode;
use serde_json::json;
use support::*;

async fn sign_in_pretending_to_be(app: &Router, pretend_address: &str) -> Reply {
    Visit::new(app)
        .with_header("x-forwarded-for", pretend_address)
        .send(
            "POST",
            "/api/account/sign-in",
            Some(json!({"email": email_for("Alex"), "password": WRONG_PASSWORD})),
        )
        .await
}

#[tokio::test]
async fn a_made_up_forwarding_address_does_not_dodge_the_sign_in_pause_at_home() {
    let app = fresh_app().await;
    Person::signs_up(&app, "Alex").await;
    for pretend in 1..=5 {
        sign_in_pretending_to_be(&app, &format!("198.51.100.{pretend}")).await;
    }

    let next_try = sign_in_pretending_to_be(&app, "198.51.100.99").await;

    assert_eq!(next_try.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn ten_wrong_passwords_at_once_still_only_get_five_tries() {
    let app = fresh_app().await;
    Person::signs_up(&app, "Alex").await;
    let mut burst = tokio::task::JoinSet::new();
    for _ in 0..10 {
        let app = app.clone();
        burst.spawn(async move {
            sign_in(&app, &email_for("Alex"), WRONG_PASSWORD)
                .await
                .status
        });
    }

    let answers = burst.join_all().await;

    let tries_checked = answers
        .iter()
        .filter(|status| **status == StatusCode::UNAUTHORIZED)
        .count();
    assert_eq!(tries_checked, 5);
}
