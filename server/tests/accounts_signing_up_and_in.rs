mod support;

use axum::http::StatusCode;
use chrono::Duration;
use serde_json::json;
use support::*;

#[tokio::test]
async fn signing_up_returns_a_recovery_code_and_signs_you_in() {
    let app = fresh_app().await;

    let reply = Visit::new(&app)
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Alex", "email": "Alex@Example.com ", "password": PASSWORD})),
        )
        .await;

    assert_eq!(
        (
            reply.status,
            reply.body["recovery_code"].as_str().map(str::len),
            reply.session.is_some()
        ),
        (StatusCode::CREATED, Some(19), true)
    );
}

#[tokio::test]
async fn the_sign_in_cookie_cannot_be_read_by_page_scripts_or_sent_by_other_sites() {
    let app = fresh_app().await;

    let reply = Visit::new(&app)
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Alex", "email": "alex@example.com", "password": PASSWORD})),
        )
        .await;

    let cookie = reply.set_cookie.unwrap_or_default();
    assert!(
        cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"),
        "{cookie}"
    );
}

#[tokio::test]
async fn a_password_shorter_than_twelve_characters_is_refused() {
    let app = fresh_app().await;

    let reply = Visit::new(&app)
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Alex", "email": "alex@example.com", "password": "short pass"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn an_email_can_only_be_used_by_one_account() {
    let app = fresh_app().await;
    Person::signs_up(&app, "Alex").await;

    let reply = Visit::new(&app)
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Alex again", "email": "ALEX@example.com", "password": PASSWORD})),
        )
        .await;

    assert_eq!(
        (reply.status, reply.body["error"].clone()),
        (
            StatusCode::CONFLICT,
            json!("That email can't be used. Sign in instead, or use another.")
        )
    );
}

#[tokio::test]
async fn sign_ups_from_one_network_are_limited_to_five_an_hour() {
    let app = fresh_app().await;
    for name in ["Ann", "Ben", "Cat", "Dan", "Eve"] {
        Person::signs_up_from(&app, name, "198.51.100.4").await;
    }

    let sixth = Visit::new(&app)
        .from("198.51.100.4")
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Fay", "email": "fay@example.com", "password": PASSWORD})),
        )
        .await;

    assert_eq!(sixth.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn the_right_password_signs_you_in() {
    let app = fresh_app().await;
    Person::signs_up(&app, "Alex").await;

    let reply = sign_in(&app, &email_for("Alex"), PASSWORD).await;

    assert_eq!(
        (reply.status, reply.session.is_some()),
        (StatusCode::OK, true)
    );
}

#[tokio::test]
async fn a_wrong_password_and_an_unknown_email_get_the_same_answer() {
    let app = fresh_app().await;
    Person::signs_up(&app, "Alex").await;

    let wrong_password = sign_in(&app, &email_for("Alex"), WRONG_PASSWORD).await;
    let unknown_email = sign_in(&app, "nobody@example.com", WRONG_PASSWORD).await;

    assert_eq!(
        (wrong_password.status, wrong_password.text),
        (unknown_email.status, unknown_email.text)
    );
}

#[tokio::test]
async fn five_wrong_passwords_pause_sign_in_for_fifteen_minutes_even_with_the_right_one() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let app = app_with_clock(&clock).await;
    Person::signs_up(&app, "Alex").await;
    for _ in 0..5 {
        sign_in(&app, &email_for("Alex"), WRONG_PASSWORD).await;
    }

    let paused = sign_in(&app, &email_for("Alex"), PASSWORD).await;
    clock.move_on(Duration::minutes(15));
    let after_the_pause = sign_in(&app, &email_for("Alex"), PASSWORD).await;

    assert_eq!(
        (
            paused.status,
            paused.body["retry_after_seconds"].clone(),
            after_the_pause.status
        ),
        (StatusCode::TOO_MANY_REQUESTS, json!(900), StatusCode::OK)
    );
}

#[tokio::test]
async fn a_stranger_on_another_network_cannot_lock_you_out() {
    let app = fresh_app().await;
    Person::signs_up(&app, "Alex").await;
    for _ in 0..5 {
        Visit::new(&app)
            .from("203.0.113.66")
            .send(
                "POST",
                "/api/account/sign-in",
                Some(json!({"email": email_for("Alex"), "password": WRONG_PASSWORD})),
            )
            .await;
    }

    let from_home = sign_in(&app, &email_for("Alex"), PASSWORD).await;

    assert_eq!(from_home.status, StatusCode::OK);
}

#[tokio::test]
async fn unknown_emails_are_paused_the_same_way_so_the_pause_reveals_nothing() {
    let app = fresh_app().await;
    for _ in 0..5 {
        sign_in(&app, "nobody@example.com", WRONG_PASSWORD).await;
    }

    let reply = sign_in(&app, "nobody@example.com", WRONG_PASSWORD).await;

    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
}
