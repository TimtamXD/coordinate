mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_start_another_household_and_gets_a_key_and_join_code_for_it() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses("start_household", json!({"name": "Beach house"}))
        .await;
    let new_key = answer.field(&["agent_key"]);
    let there = agent_uses(&home.app, &new_key, "household_overview", json!({})).await;

    assert_eq!(
        (
            there.json()["name"].clone(),
            answer.field(&["join_code"]).len()
        ),
        (json!("Beach house"), 8)
    );
}

#[tokio::test]
async fn an_agent_can_join_a_household_with_a_code_and_its_new_key_only_opens_that_one() {
    let home = TestHome::set_up().await;
    let jordan = Person::signs_up(&home.app, "Jordan").await;
    let theirs = jordan.starts_household("Jordan's place").await;

    let answer = home
        .alex_agent_uses("join_household", json!({"code": theirs.join_code}))
        .await;
    let new_key = answer.field(&["agent_key"]);
    let with_new_key = agent_uses(&home.app, &new_key, "household_overview", json!({})).await;
    let with_old_key = home.alex_agent_uses("household_overview", json!({})).await;

    assert_eq!(
        (
            with_new_key.json()["name"].clone(),
            with_old_key.json()["name"].clone()
        ),
        (json!("Jordan's place"), json!("Our place"))
    );
}

#[tokio::test]
async fn an_agent_guessing_join_codes_is_paused_like_a_person() {
    let home = TestHome::set_up().await;
    for guess in 10_000_000..10_000_010 {
        home.alex_agent_uses("join_household", json!({"code": guess.to_string()}))
            .await;
    }

    let answer = home
        .alex_agent_uses("join_household", json!({"code": "22222222"}))
        .await;

    assert!(answer.is_error && answer.text.contains("paused"));
}

#[tokio::test]
async fn an_agent_can_list_every_household_its_person_is_in() {
    let home = TestHome::set_up().await;
    home.alex.starts_household("Beach house").await;

    let answer = home.alex_agent_uses("list_my_households", json!({})).await;

    let names: Vec<_> = answer
        .json()
        .as_array()
        .expect("households")
        .iter()
        .map(|household| household["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("Our place"), json!("Beach house")]);
}

#[tokio::test]
async fn an_agent_can_replace_its_own_key_and_the_old_one_stops_working() {
    let home = TestHome::set_up().await;

    let answer = home.alex_agent_uses("replace_my_key", json!({})).await;
    let with_old = home.as_alex("GET", "/api/items", None).await;
    let with_new = home
        .with_key(&answer.field(&["key"]), "GET", "/api/items", None)
        .await;

    assert_eq!(
        (with_old.status, with_new.status),
        (StatusCode::UNAUTHORIZED, StatusCode::OK)
    );
}
