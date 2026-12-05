mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn an_ai_app_without_a_key_is_told_where_to_sign_in() {
    let app = fresh_app().await;

    let reply = from_site(Visit::new(&app).sent_by_another_site())
        .send("POST", "/mcp", Some(rpc("initialize", json!({}))))
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        reply.www_authenticate.as_deref(),
        Some(r#"Bearer resource_metadata="https://coordinate.example/.well-known/oauth-protected-resource/mcp""#)
    );
}

#[tokio::test]
async fn the_address_people_paste_is_described_as_coordinate_s_own_sign_in() {
    let app = fresh_app().await;

    let resource = from_site(Visit::new(&app))
        .send("GET", "/.well-known/oauth-protected-resource/mcp", None)
        .await
        .body;
    let server = from_site(Visit::new(&app))
        .send("GET", "/.well-known/oauth-authorization-server", None)
        .await
        .body;

    assert_eq!(resource["resource"], "https://coordinate.example/mcp");
    assert_eq!(resource["authorization_servers"], json!(["https://coordinate.example"]));
    assert_eq!(server["authorization_endpoint"], "https://coordinate.example/oauth/authorize");
    assert_eq!(server["token_endpoint"], "https://coordinate.example/oauth/token");
    assert_eq!(server["registration_endpoint"], "https://coordinate.example/oauth/register");
    assert_eq!(server["code_challenge_methods_supported"], json!(["S256"]));
}

#[tokio::test]
async fn once_allowed_an_app_works_in_the_household_that_was_chosen() {
    let home = TestHome::set_up().await;
    let grok = grok_connects(&home).await;

    let overview = agent_uses(&home.app, &grok.access_token, "household_overview", json!({})).await;

    assert!(!overview.is_error, "{}", overview.text);
    assert!(overview.text.contains("Our place"), "{}", overview.text);
}

#[tokio::test]
async fn the_consent_page_shows_the_app_s_name_and_where_it_will_send_you_back() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;

    let shown = home
        .alex
        .send(
            "GET",
            &format!("/api/oauth/client?client_id={client_id}&redirect_uri=https%3A%2F%2Fgrok.com%2Foauth%2Fcallback"),
            None,
        )
        .await
        .body;

    assert_eq!((shown["name"].as_str(), shown["returns_to"].as_str()), (Some("Grok"), Some("grok.com")));
}

#[tokio::test]
async fn a_wrong_code_verifier_is_refused() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;
    let allowed = allows(&home.alex, &client_id, &home.household_id).await;
    let code = code_in(&text_at(&allowed.body, &["redirect_to"]));

    let reply = exchanges(&home.app, &client_id, &code, "not-the-verifier-that-was-used-at-all-000000").await;

    assert_eq!((reply.status, reply.body["error"].as_str()), (StatusCode::BAD_REQUEST, Some("invalid_grant")));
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
        (plain_web.status, plain_web.body["error"].as_str(), this_computer.status),
        (StatusCode::BAD_REQUEST, Some("invalid_redirect_uri"), StatusCode::CREATED)
    );
}

#[tokio::test]
async fn allowing_refuses_a_return_address_the_app_did_not_register() {
    let home = TestHome::set_up().await;
    let client_id = grok_registers(&home.app).await;
    let mut request = approval(&client_id, &home.household_id);
    request["redirect_uri"] = json!("https://evil.example/steal");

    let reply = home.alex.send("POST", "/api/oauth/approve", Some(request)).await;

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
        .send("POST", "/api/oauth/approve", Some(approval(&client_id, &home.household_id)))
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
async fn refreshing_gives_new_tokens_and_the_old_access_stops_working() {
    let home = TestHome::set_up().await;
    let grok = grok_connects(&home).await;

    let refreshed = refreshes(&home.app, &grok.client_id, &grok.refresh_token).await.body;
    let new_access = text_at(&refreshed, &["access_token"]);
    let with_old = agent_uses(&home.app, &grok.access_token, "household_overview", json!({})).await;
    let with_new = agent_uses(&home.app, &new_access, "household_overview", json!({})).await;

    assert!(with_old.text.is_empty() && !with_new.is_error);
}

#[tokio::test]
async fn reusing_an_old_refresh_token_disconnects_the_app_in_case_it_was_stolen() {
    let home = TestHome::set_up().await;
    let grok = grok_connects(&home).await;
    let refreshed = refreshes(&home.app, &grok.client_id, &grok.refresh_token).await.body;
    let new_access = text_at(&refreshed, &["access_token"]);

    let reused = refreshes(&home.app, &grok.client_id, &grok.refresh_token).await;
    let with_new = home.with_key(&new_access, "GET", "/api/items", None).await;

    assert_eq!((reused.body["error"].as_str(), with_new.status), (Some("invalid_grant"), StatusCode::UNAUTHORIZED));
}

#[tokio::test]
async fn connected_apps_are_listed_and_disconnecting_one_stops_it_straight_away() {
    let home = TestHome::set_up().await;
    let grok = grok_connects(&home).await;
    let listed = home.alex.in_household(&home.household_id, "GET", "/api/oauth/connections", None).await.body;
    let connection_id = listed[0]["id"].as_str().unwrap_or_default().to_string();

    let disconnected = home
        .alex
        .in_household(&home.household_id, "DELETE", &format!("/api/oauth/connections/{connection_id}"), None)
        .await;
    let with_token = home.with_key(&grok.access_token, "GET", "/api/items", None).await;

    assert_eq!(listed[0]["name"], "Grok");
    assert_eq!((disconnected.status, with_token.status), (StatusCode::NO_CONTENT, StatusCode::UNAUTHORIZED));
}

#[tokio::test]
async fn an_app_cannot_disconnect_apps_only_a_person_can() {
    let home = TestHome::set_up().await;
    let grok = grok_connects(&home).await;

    let listed = home.with_key(&grok.access_token, "GET", "/api/oauth/connections", None).await;

    assert_eq!(listed.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn leaving_the_household_disconnects_your_apps_there() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;
    let client_id = grok_registers(&home.app).await;
    let allowed = allows(&sam, &client_id, &home.household_id).await;
    let code = code_in(&text_at(&allowed.body, &["redirect_to"]));
    let token = text_at(&exchanges(&home.app, &client_id, &code, VERIFIER).await.body, &["access_token"]);

    sam.in_household(&home.household_id, "POST", "/api/household/leave", None).await;
    let with_token = home.with_key(&token, "GET", "/api/items", None).await;

    assert_eq!(with_token.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn changing_your_password_disconnects_your_apps() {
    let home = TestHome::set_up().await;
    let grok = grok_connects(&home).await;

    home.alex
        .send("POST", "/api/account/password", Some(json!({"current_password": PASSWORD, "new_password": NEW_PASSWORD})))
        .await;
    let with_token = home.with_key(&grok.access_token, "GET", "/api/items", None).await;

    assert_eq!(with_token.status, StatusCode::UNAUTHORIZED);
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
