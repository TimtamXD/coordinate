mod support;

use serde_json::{Value, json};
use support::*;

async fn alex_s_agent_says_hello_as(home: &TestHome, client_name: &str) {
    home.as_alex(
        "POST",
        "/mcp",
        Some(rpc(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "clientInfo": {"name": client_name}}),
        )),
    )
    .await;
}

async fn agents_alex_sees(home: &TestHome) -> Value {
    home.alex
        .in_household(&home.household_id, "GET", "/api/agents", None)
        .await
        .body
}

async fn alex_renames(home: &TestHome, agent: &str, name: &str) -> u16 {
    home.alex
        .in_household(
            &home.household_id,
            "POST",
            "/api/agents/rename",
            Some(json!({"agent": agent, "name": name})),
        )
        .await
        .status
        .as_u16()
}

async fn who_made_the_latest_change(home: &TestHome) -> String {
    let activity = home
        .alex
        .in_household(&home.household_id, "GET", "/api/activity", None)
        .await
        .body;
    text_at(&activity[0], &["agent"])
}

fn names_of(agents: &Value) -> Vec<String> {
    agents
        .as_array()
        .expect("a list of agents")
        .iter()
        .map(|agent| text_at(agent, &["name"]))
        .collect()
}

#[tokio::test]
async fn an_app_that_signs_in_from_grok_is_called_grok_whatever_it_calls_itself() {
    let home = TestHome::set_up().await;
    let client_id = text_at(
        &app_registers(&home.app, "cursor", GROK_RETURN).await.body,
        &["client_id"],
    );

    let consent = home
        .alex
        .send(
            "GET",
            &format!("/api/oauth/client?client_id={client_id}&redirect_uri={GROK_RETURN}"),
            None,
        )
        .await
        .body;

    assert_eq!(consent["name"], json!("Grok"));
}

#[tokio::test]
async fn an_ai_app_someone_connected_shows_up_with_the_person_it_works_for() {
    let home = TestHome::set_up().await;
    grok_connects(&home).await;

    let agents = agents_alex_sees(&home).await;

    assert_eq!(names_of(&agents), vec!["Grok"]);
    assert_eq!(agents[0]["person"], json!("Alex"));
    assert_eq!(agents[0]["is_mine"], json!(true));
}

#[tokio::test]
async fn an_agent_using_a_key_shows_up_under_the_name_it_gave() {
    let home = TestHome::set_up().await;
    alex_s_agent_says_hello_as(&home, "cursor").await;

    let agents = agents_alex_sees(&home).await;

    assert_eq!(names_of(&agents), vec!["cursor"]);
}

#[tokio::test]
async fn renaming_an_agent_changes_its_name_on_changes_it_already_made_and_new_ones() {
    let home = TestHome::set_up().await;
    alex_s_agent_says_hello_as(&home, "cursor").await;
    home.alex_agent_uses("add_item", milk()).await;

    let status = alex_renames(&home, "cursor", "Grok").await;
    let earlier_change_by = who_made_the_latest_change(&home).await;
    home.alex_agent_uses("add_item", json!({"name": "Eggs", "place": "fridge"}))
        .await;
    let later_change_by = who_made_the_latest_change(&home).await;

    assert_eq!(status, 204);
    assert_eq!(
        (earlier_change_by.as_str(), later_change_by.as_str()),
        ("Grok", "Grok")
    );
    assert_eq!(names_of(&agents_alex_sees(&home).await), vec!["Grok"]);
}

#[tokio::test]
async fn an_agent_name_can_t_be_blank() {
    let home = TestHome::set_up().await;
    alex_s_agent_says_hello_as(&home, "cursor").await;

    let status = alex_renames(&home, "cursor", "   ").await;

    assert_eq!(status, 422);
}

#[tokio::test]
async fn nobody_can_rename_someone_else_s_agent() {
    let home = TestHome::set_up().await;
    alex_s_agent_says_hello_as(&home, "cursor").await;
    let sam = home.sam_joins().await;

    let renamed = sam
        .in_household(
            &home.household_id,
            "POST",
            "/api/agents/rename",
            Some(json!({"agent": "cursor", "name": "Sam's bot"})),
        )
        .await;

    assert_eq!(renamed.status.as_u16(), 404);
    assert_eq!(names_of(&agents_alex_sees(&home).await), vec!["cursor"]);
}

#[tokio::test]
async fn an_agent_can_list_the_household_s_agents_and_rename_itself() {
    let home = TestHome::set_up().await;
    alex_s_agent_says_hello_as(&home, "cursor").await;

    let renamed = home
        .alex_agent_uses("rename_agent", json!({"agent": "cursor", "name": "Grok"}))
        .await;
    let listed = home.alex_agent_uses("list_agents", json!({})).await;

    assert!(!renamed.is_error, "{}", renamed.text);
    assert_eq!(names_of(&listed.json()), vec!["Grok"]);
}

#[tokio::test]
async fn an_agent_can_check_whether_the_server_sits_near_its_database() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses("server_region_advice", json!({}))
        .await;

    assert_eq!((answer.is_error, answer.text.as_str()), (false, "null"));
}
