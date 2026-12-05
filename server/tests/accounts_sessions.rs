mod support;

use axum::http::StatusCode;
use chrono::Duration;
use serde_json::json;
use support::*;

#[tokio::test]
async fn your_account_shows_your_name_email_and_households() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;
    alex.starts_household("Our place").await;

    let reply = alex.send("GET", "/api/account", None).await;

    assert_eq!(
        (
            reply.body["name"].clone(),
            reply.body["email"].clone(),
            reply.body["households"][0]["name"].clone(),
            reply.body["households"][0]["role"].clone()
        ),
        (
            json!("Alex"),
            json!("alex@example.com"),
            json!("Our place"),
            json!("owner")
        )
    );
}

#[tokio::test]
async fn account_pages_need_you_to_be_signed_in() {
    let app = fresh_app().await;

    let reply = Visit::new(&app).send("GET", "/api/account", None).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn changes_sent_from_another_website_are_refused() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;

    let reply = alex
        .visit()
        .sent_by_another_site()
        .send("POST", "/api/households", Some(json!({"name": "Sneaky"})))
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn signing_out_ends_this_browsers_session() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;

    alex.send("POST", "/api/account/sign-out", None).await;
    let reply = alex.send("GET", "/api/account", None).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn signing_out_everywhere_ends_every_session_including_this_one() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;
    let laptop = sign_in(&app, &email_for("Alex"), PASSWORD)
        .await
        .session
        .expect("laptop");

    alex.send("POST", "/api/account/sign-out-everywhere", None)
        .await;
    let reply = Visit::new(&app)
        .with_session(&laptop)
        .send("GET", "/api/account", None)
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_session_ends_after_thirty_days_without_use() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let app = app_with_clock(&clock).await;
    let alex = Person::signs_up(&app, "Alex").await;

    clock.move_on(Duration::days(31));
    let reply = alex.send("GET", "/api/account", None).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}
