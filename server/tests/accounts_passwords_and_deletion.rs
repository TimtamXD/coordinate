mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn the_recovery_code_resets_a_forgotten_password_and_gives_a_new_code() {
    let app = fresh_app().await;
    let sign_up = Visit::new(&app)
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Alex", "email": "alex@example.com", "password": PASSWORD})),
        )
        .await;
    let recovery_code = text_at(&sign_up.body, &["recovery_code"]);

    let reset = Visit::new(&app)
        .send(
            "POST",
            "/api/account/reset-password",
            Some(json!({"email": "alex@example.com", "recovery_code": recovery_code.to_lowercase(), "new_password": NEW_PASSWORD})),
        )
        .await;
    let with_new_password = sign_in(&app, "alex@example.com", NEW_PASSWORD).await;

    assert_eq!(
        (
            reset.status,
            reset.body["recovery_code"]
                .as_str()
                .map(|code| code != recovery_code),
            with_new_password.status
        ),
        (StatusCode::OK, Some(true), StatusCode::OK)
    );
}

#[tokio::test]
async fn a_recovery_code_works_only_once() {
    let app = fresh_app().await;
    let sign_up = Visit::new(&app)
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Alex", "email": "alex@example.com", "password": PASSWORD})),
        )
        .await;
    let recovery_code = text_at(&sign_up.body, &["recovery_code"]);
    let reset = json!({"email": "alex@example.com", "recovery_code": recovery_code, "new_password": NEW_PASSWORD});
    Visit::new(&app)
        .send("POST", "/api/account/reset-password", Some(reset.clone()))
        .await;

    let second_time = Visit::new(&app)
        .send("POST", "/api/account/reset-password", Some(reset))
        .await;

    assert_eq!(second_time.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn resetting_the_password_signs_out_every_other_device() {
    let app = fresh_app().await;
    let sign_up = Visit::new(&app)
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Alex", "email": "alex@example.com", "password": PASSWORD})),
        )
        .await;
    let old_session = sign_up.session.clone().expect("session");

    Visit::new(&app)
        .send(
            "POST",
            "/api/account/reset-password",
            Some(json!({"email": "alex@example.com", "recovery_code": text_at(&sign_up.body, &["recovery_code"]), "new_password": NEW_PASSWORD})),
        )
        .await;
    let reply = Visit::new(&app)
        .with_session(&old_session)
        .send("GET", "/api/account", None)
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_wrong_current_password_is_refused_without_signing_you_out() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;

    let reply = alex
        .send(
            "POST",
            "/api/account/password",
            Some(json!({"current_password": WRONG_PASSWORD, "new_password": NEW_PASSWORD})),
        )
        .await;
    let still_signed_in = alex.send("GET", "/api/account", None).await;

    assert_eq!(
        (reply.status, still_signed_in.status),
        (StatusCode::FORBIDDEN, StatusCode::OK)
    );
}

#[tokio::test]
async fn changing_the_password_signs_out_every_other_device_but_this_one() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;
    let alex_on_the_laptop = Person::signs_in(&app, "Alex").await;

    alex.send(
        "POST",
        "/api/account/password",
        Some(json!({"current_password": PASSWORD, "new_password": NEW_PASSWORD})),
    )
    .await;
    let here = alex.send("GET", "/api/account", None).await;
    let laptop = alex_on_the_laptop.send("GET", "/api/account", None).await;

    assert_eq!(
        (here.status, laptop.status),
        (StatusCode::OK, StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn a_changed_password_is_the_one_that_signs_you_in() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;

    alex.send(
        "POST",
        "/api/account/password",
        Some(json!({"current_password": PASSWORD, "new_password": NEW_PASSWORD})),
    )
    .await;
    let with_old = sign_in(&app, &email_for("Alex"), PASSWORD).await;
    let with_new = sign_in(&app, &email_for("Alex"), NEW_PASSWORD).await;

    assert_eq!(
        (with_old.status, with_new.status),
        (StatusCode::UNAUTHORIZED, StatusCode::OK)
    );
}

#[tokio::test]
async fn deleting_your_account_needs_your_password_and_then_you_cannot_sign_in() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;

    let refused = alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": WRONG_PASSWORD})),
        )
        .await;
    let deleted = alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD})),
        )
        .await;
    let sign_in_after = sign_in(&app, &email_for("Alex"), PASSWORD).await;

    assert_eq!(
        (refused.status, deleted.status, sign_in_after.status),
        (
            StatusCode::FORBIDDEN,
            StatusCode::NO_CONTENT,
            StatusCode::UNAUTHORIZED
        )
    );
}

#[tokio::test]
async fn the_only_owner_of_a_shared_household_must_hand_over_before_deleting_their_account() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;
    let household = alex.starts_household("Our place").await;
    Person::signs_up(&app, "Sam")
        .await
        .joins_with(&household.join_code)
        .await;

    let reply = alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn a_deleted_account_shows_as_former_member_in_the_household_it_left() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;
    let household = alex.starts_household("Our place").await;
    let sam = Person::signs_up(&app, "Sam").await;
    sam.joins_with(&household.join_code).await;
    let sam_key = sam.new_agent_key(&household.id).await;
    sam.send(
        "POST",
        "/mcp",
        Some(json!({"jsonrpc": "2.0", "id": 1, "method": "ping"})),
    )
    .await;
    Visit::new(&app)
        .with_key(&sam_key)
        .send(
            "POST",
            "/api/items",
            Some(json!({"name": "Milk", "place": "fridge"})),
        )
        .await;

    sam.send(
        "DELETE",
        "/api/account",
        Some(json!({"password": PASSWORD})),
    )
    .await;
    let activity = alex
        .in_household(&household.id, "GET", "/api/activity", None)
        .await;

    assert_eq!(activity.body[0]["member_name"], json!("Former member"));
}
