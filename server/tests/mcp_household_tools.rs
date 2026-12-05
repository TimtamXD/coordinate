mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_see_the_household_name_its_role_and_the_people_without_their_keys() {
    let home = TestHome::set_up().await;
    home.invite_sam().await;

    let answer = home.alex_agent_uses("household_overview", json!({})).await;

    let overview = answer.json();
    assert_eq!(
        (
            overview["name"].clone(),
            overview["my_role"].clone(),
            overview["people"].as_array().map(Vec::len),
            answer.text.contains(&home.alex_key),
        ),
        (json!("Our place"), json!("owner"), Some(2), false)
    );
}

#[tokio::test]
async fn an_owners_agent_makes_a_join_code_that_lets_a_partner_join() {
    let home = TestHome::set_up().await;
    let jordan = Person::signs_up(&home.app, "Jordan").await;

    let answer = home.alex_agent_uses("make_join_code", json!({})).await;
    let joined = jordan.joins_with(&answer.field(&["join_code"])).await;

    assert_eq!(joined.status, StatusCode::OK);
}

#[tokio::test]
async fn a_members_agent_cannot_make_a_join_code() {
    let home = TestHome::set_up().await;
    let (_, sam_key) = home.invite_sam().await;

    let answer = agent_uses(&home.app, &sam_key, "make_join_code", json!({})).await;

    assert!(answer.is_error && answer.text.contains("Only an owner"));
}

#[tokio::test]
async fn an_owners_agent_can_rename_the_household_and_the_dashboard_shows_it() {
    let home = TestHome::set_up().await;

    home.alex_agent_uses("rename_household", json!({"name": "The flat"}))
        .await;
    let account = home.alex.send("GET", "/api/account", None).await;

    assert_eq!(account.body["households"][0]["name"], json!("The flat"));
}

#[tokio::test]
async fn an_owners_agent_can_remove_someone_and_their_key_stops_working() {
    let home = TestHome::set_up().await;
    let (sam_id, sam_key) = home.invite_sam().await;

    let answer = home
        .alex_agent_uses("remove_person", json!({"person_id": sam_id}))
        .await;
    let with_sam_key = home.with_key(&sam_key, "GET", "/api/items", None).await;

    assert_eq!(
        (answer.is_error, with_sam_key.status),
        (false, StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn an_agent_cannot_remove_someone_from_another_household() {
    let home = TestHome::set_up().await;
    let jordan = Person::signs_up(&home.app, "Jordan").await;
    let elsewhere = jordan.starts_household("Jordan's place").await;
    let jordan_id = jordan.member_id_in(&elsewhere.id).await;

    let answer = home
        .alex_agent_uses("remove_person", json!({"person_id": jordan_id}))
        .await;
    let still_there = jordan
        .in_household(&elsewhere.id, "GET", "/api/members/me", None)
        .await;

    assert_eq!(
        (answer.is_error, still_there.status),
        (true, StatusCode::OK)
    );
}

#[tokio::test]
async fn an_owners_agent_can_make_someone_else_an_owner() {
    let home = TestHome::set_up().await;
    let (sam_id, _) = home.invite_sam().await;

    home.alex_agent_uses("make_owner", json!({"person_id": sam_id}))
        .await;
    let people = home.people_in_dashboard().await;

    let sam = people
        .as_array()
        .expect("people")
        .iter()
        .find(|person| person["id"] == json!(sam_id))
        .expect("Sam")
        .clone();
    assert_eq!(sam["role"], json!("owner"));
}

#[tokio::test]
async fn a_members_agent_can_leave_and_then_its_key_stops_working() {
    let home = TestHome::set_up().await;
    let (_, sam_key) = home.invite_sam().await;

    let answer = agent_uses(&home.app, &sam_key, "leave_household", json!({})).await;
    let afterwards = home.with_key(&sam_key, "GET", "/api/items", None).await;

    assert_eq!(
        (answer.is_error, afterwards.status),
        (false, StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn the_only_owners_agent_cannot_leave_while_others_remain() {
    let home = TestHome::set_up().await;
    home.invite_sam().await;

    let answer = home.alex_agent_uses("leave_household", json!({})).await;

    assert!(answer.is_error);
}

#[tokio::test]
async fn an_agent_deleting_the_household_must_type_its_exact_name() {
    let home = TestHome::set_up().await;

    let wrong = home
        .alex_agent_uses("delete_household", json!({"confirm_name": "our place"}))
        .await;
    let right = home
        .alex_agent_uses("delete_household", json!({"confirm_name": "Our place"}))
        .await;
    let account = home.alex.send("GET", "/api/account", None).await;

    assert_eq!(
        (
            wrong.is_error,
            right.is_error,
            account.body["households"].clone()
        ),
        (true, false, json!([]))
    );
}
