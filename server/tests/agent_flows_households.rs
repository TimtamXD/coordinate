mod support;

use serde_json::{Value, json};
use support::{Person, TestHome, ToolAnswer, agent_uses, text_at};

async fn agent(home: &TestHome, tool: &str, arguments: Value) -> ToolAnswer {
    home.alex_agent_uses(tool, arguments).await
}

#[tokio::test]
async fn an_agent_can_invite_someone_with_a_join_code() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let invitation = agent(&home, "make_join_code", json!({})).await.json();
    sam.joins_with(invitation["join_code"].as_str().expect("join code"))
        .await;
    let people = agent(&home, "household_overview", json!({})).await.json();

    assert_eq!(people["people"][1]["name"], json!("Sam"));
}

#[tokio::test]
async fn an_agent_can_start_a_household() {
    let home = TestHome::set_up().await;

    let started = agent(&home, "start_household", json!({"name": "Beach house"}))
        .await
        .json();
    let new_key = started["agent_key"].as_str().expect("new key");
    let there = agent_uses(&home.app, new_key, "household_overview", json!({})).await;

    assert_eq!(there.json()["name"], json!("Beach house"));
}

#[tokio::test]
async fn an_agent_can_join_with_a_code() {
    let home = TestHome::set_up().await;
    let jordan = Person::signs_up(&home.app, "Jordan").await;
    let theirs = jordan.starts_household("Jordan's place").await;

    let wrong = agent(&home, "join_household", json!({"code": "00000000"})).await;
    let joined = agent(&home, "join_household", json!({"code": theirs.join_code}))
        .await
        .json();

    assert_eq!(
        (wrong.is_error, joined["household"]["name"].clone()),
        (true, json!("Jordan's place"))
    );
}

#[tokio::test]
async fn an_agent_can_manage_a_household() {
    let home = TestHome::set_up().await;
    let (sam_id, sam_key) = home.invite_sam().await;

    let before = agent(&home, "household_overview", json!({})).await.json();
    agent(&home, "remove_person", json!({"person_id": sam_id})).await;
    let new_code = agent(&home, "make_join_code", json!({})).await.json();
    let with_sam_key = home.with_key(&sam_key, "GET", "/api/items", None).await;

    assert_eq!(
        (
            before["people"].as_array().map(Vec::len),
            with_sam_key.status.as_u16(),
            new_code["join_code"].as_str().map(str::len),
        ),
        (Some(2), 401, Some(8))
    );
}

#[tokio::test]
async fn an_agent_can_leave_a_household() {
    let home = TestHome::set_up().await;
    let (_, sam_key) = home.invite_sam().await;

    let left = agent_uses(&home.app, &sam_key, "leave_household", json!({})).await;
    let people = agent(&home, "household_overview", json!({})).await.json();

    assert_eq!(
        (left.is_error, people["people"].as_array().map(Vec::len)),
        (false, Some(1))
    );
}

#[tokio::test]
async fn an_agent_can_invite_and_join_with_a_link() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;
    let sams_place = sam.starts_household("Sam's flat").await;
    let sams_agent = sam.new_agent_key(&sams_place.id).await;

    let invite = agent(&home, "invite_link", json!({})).await.json();
    let link = format!(
        "https://coordinate.example{}",
        text_at(&invite, &["link_path"])
    );
    let joined = agent_uses(
        &home.app,
        &sams_agent,
        "join_household",
        json!({"code": link}),
    )
    .await;
    let people = agent(&home, "household_overview", json!({})).await.json();

    assert!(!joined.is_error, "{}", joined.text);
    assert_eq!(people["people"][1]["name"], json!("Sam"));
}

#[tokio::test]
async fn an_agent_can_stop_an_invite_link() {
    let home = TestHome::set_up().await;
    let first = agent(&home, "invite_link", json!({})).await.json();

    agent(&home, "stop_invite_link", json!({})).await;
    let next = agent(&home, "invite_link", json!({})).await.json();

    assert_ne!(first["token"], next["token"]);
}
