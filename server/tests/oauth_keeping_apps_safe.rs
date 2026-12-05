mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_wrong_code_verifier_is_refused() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;
    let allowed = allows(&home.alex, &client_id, &home.household_id).await;
    let code = code_in(&text_at(&allowed.body, &["redirect_to"]));

    let reply = exchanges(
        &home.app,
        &client_id,
        &code,
        "not-the-verifier-that-was-used-at-all-000000",
    )
    .await;

    assert_eq!(
        (reply.status, reply.body["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("invalid_grant"))
    );
}

#[tokio::test]
async fn a_sign_in_code_works_only_once() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;
    let allowed = allows(&home.alex, &client_id, &home.household_id).await;
    let code = code_in(&text_at(&allowed.body, &["redirect_to"]));
    exchanges(&home.app, &client_id, &code, VERIFIER).await;

    let again = exchanges(&home.app, &client_id, &code, VERIFIER).await;

    assert_eq!(again.body["error"], "invalid_grant");
}

#[tokio::test]
async fn an_app_must_return_people_to_a_secure_address_or_this_computer() {
    let app = fresh_app().await;

    let plain_web = app_registers(&app, "Sneaky", "http://evil.example/callback").await;
    let this_computer = app_registers(&app, "Claude Code", "http://localhost:3118/callback").await;

    assert_eq!(
        (
            plain_web.status,
            plain_web.body["error"].as_str(),
            this_computer.status
        ),
        (
            StatusCode::BAD_REQUEST,
            Some("invalid_redirect_uri"),
            StatusCode::CREATED
        )
    );
}

#[tokio::test]
async fn allowing_refuses_a_return_address_the_app_did_not_register() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;
    let mut request = approval(&client_id, &home.household_id);
    request["redirect_uri"] = json!("https://evil.example/steal");

    let reply = home
        .alex
        .send("POST", "/api/oauth/approve", Some(request))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn another_website_cannot_press_allow_for_you() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;

    let reply = home
        .alex
        .visit()
        .sent_by_another_site()
        .send(
            "POST",
            "/api/oauth/approve",
            Some(approval(&client_id, &home.household_id)),
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn you_can_only_allow_an_app_into_a_household_you_are_in() {
    let home = TestHome::set_up().await;
    let stranger = Person::signs_up(&home.app, "Jordan").await;
    let client_id = grok_registers(&home.app).await;

    let reply = allows(&stranger, &client_id, &home.household_id).await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn reusing_an_old_refresh_token_disconnects_the_app_in_case_it_was_stolen() {
    let home = TestHome::set_up().await;
    let grok = grok_connects(&home).await;
    let refreshed = refreshes(&home.app, &grok.client_id, &grok.refresh_token)
        .await
        .body;
    let new_access = text_at(&refreshed, &["access_token"]);

    let reused = refreshes(&home.app, &grok.client_id, &grok.refresh_token).await;
    let with_new = home.with_key(&new_access, "GET", "/api/items", None).await;

    assert_eq!(
        (reused.body["error"].as_str(), with_new.status),
        (Some("invalid_grant"), StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn registering_apps_is_paused_after_many_tries_from_one_network() {
    let app = fresh_app().await;
    for _ in 0..20 {
        app_registers(&app, "Grok", GROK_RETURN).await;
    }

    let one_more = app_registers(&app, "Grok", GROK_RETURN).await;

    assert_eq!(one_more.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn sign_in_answers_are_never_kept_in_a_cache() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;
    let allowed = allows(&home.alex, &client_id, &home.household_id).await;
    let code = code_in(&text_at(&allowed.body, &["redirect_to"]));

    let reply = exchanges(&home.app, &client_id, &code, VERIFIER).await;

    assert_eq!(reply.cache_control.as_deref(), Some("no-store"));
}

#[tokio::test]
async fn swapping_a_code_must_name_the_same_return_address() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;
    let allowed = allows(&home.alex, &client_id, &home.household_id).await;
    let code = code_in(&text_at(&allowed.body, &["redirect_to"]));
    let form = format!(
        "grant_type=authorization_code&code={code}&code_verifier={VERIFIER}&client_id={client_id}"
    );

    let reply = from_site(Visit::new(&home.app).sent_by_another_site())
        .send_form("/oauth/token", &form)
        .await;

    assert_eq!(reply.body["error"], "invalid_grant");
}
