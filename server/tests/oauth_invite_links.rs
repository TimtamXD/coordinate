mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

async fn invite_token(home: &TestHome) -> String {
    let reply = home
        .alex
        .in_household(
            &home.household_id,
            "POST",
            "/api/household/invite-link",
            None,
        )
        .await;
    text_at(&reply.body, &["token"])
}

#[tokio::test]
async fn an_ai_app_given_an_invite_link_is_told_to_sign_in_for_that_link() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;

    let reply = from_site(Visit::new(&home.app).sent_by_another_site())
        .send(
            "POST",
            &format!("/i/{token}"),
            Some(rpc("initialize", json!({}))),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        reply.www_authenticate,
        Some(format!(
            r#"Bearer resource_metadata="https://coordinate.example/.well-known/oauth-protected-resource/i/{token}""#
        ))
    );
}

#[tokio::test]
async fn the_invite_link_is_described_as_its_own_address_signed_in_through_coordinate() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;

    let resource = from_site(Visit::new(&home.app))
        .send(
            "GET",
            &format!("/.well-known/oauth-protected-resource/i/{token}"),
            None,
        )
        .await
        .body;

    assert_eq!(
        resource["resource"],
        json!(format!("https://coordinate.example/i/{token}"))
    );
    assert_eq!(
        resource["authorization_servers"],
        json!(["https://coordinate.example"])
    );
}

#[tokio::test]
async fn a_connected_app_keeps_working_at_the_invite_address_after_the_link_stops() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;
    let grok = grok_connects(&home).await;
    home.alex
        .in_household(
            &home.household_id,
            "DELETE",
            "/api/household/invite-link",
            None,
        )
        .await;

    let reply = Visit::new(&home.app)
        .sent_by_another_site()
        .with_key(&grok.access_token)
        .send(
            "POST",
            &format!("/i/{token}"),
            Some(rpc("tools/list", json!({}))),
        )
        .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.body["result"]["tools"].is_array(), "{}", reply.text);
}

#[tokio::test]
async fn a_person_opening_the_invite_link_in_a_browser_gets_the_dashboard() {
    let home = TestHome::set_up().await;
    let token = invite_token(&home).await;

    let page = Visit::new(&home.app)
        .send("GET", &format!("/i/{token}"), None)
        .await;

    assert_eq!(page.status, StatusCode::OK);
}
