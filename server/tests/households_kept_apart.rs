mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn one_person_can_be_in_two_households_and_each_keeps_its_own_fridge() {
    let home = TestHome::set_up().await;
    let mums_house = home.alex.starts_household("Mum's house").await;
    home.alex
        .in_household(
            &mums_house.id,
            "POST",
            "/api/items",
            Some(json!({"name": "Scones", "place": "pantry"})),
        )
        .await;
    home.as_alex("POST", "/api/items", Some(milk())).await;

    let our_place = home
        .alex
        .in_household(&home.household_id, "GET", "/api/items", None)
        .await;
    let at_mums = home
        .alex
        .in_household(&mums_house.id, "GET", "/api/items", None)
        .await;

    assert_eq!(
        (
            our_place.body[0]["name"].clone(),
            our_place.body.as_array().map(Vec::len),
            at_mums.body[0]["name"].clone()
        ),
        (json!("Milk"), Some(1), json!("Scones"))
    );
}

#[tokio::test]
async fn nobody_can_open_a_household_they_are_not_in() {
    let home = TestHome::set_up().await;
    let mallory = Person::signs_up(&home.app, "Mallory").await;

    let reply = mallory
        .in_household(&home.household_id, "GET", "/api/items", None)
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn an_agent_key_only_ever_sees_its_own_household() {
    let home = TestHome::set_up().await;
    let mallory = Person::signs_up(&home.app, "Mallory").await;
    let mallorys_place = mallory.starts_household("Mallory's place").await;
    let mallory_key = mallory.new_agent_key(&mallorys_place.id).await;
    home.as_alex("POST", "/api/items", Some(milk())).await;

    let with_household_header = Visit::new(&home.app)
        .with_key(&mallory_key)
        .in_household(&home.household_id)
        .send("GET", "/api/items", None)
        .await;

    assert_eq!(with_household_header.body, json!([]));
}

#[tokio::test]
async fn a_record_from_another_household_cannot_be_changed_or_undone() {
    let home = TestHome::set_up().await;
    let added = home.as_alex("POST", "/api/items", Some(milk())).await;
    let milk_id = added.body["id"].as_str().expect("id").to_string();
    let activity = home.as_alex("GET", "/api/activity", None).await;
    let change_id = activity.body[0]["id"].as_str().expect("change").to_string();
    let mallory = Person::signs_up(&home.app, "Mallory").await;
    let mallorys_place = mallory.starts_household("Mallory's place").await;
    let mallory_key = mallory.new_agent_key(&mallorys_place.id).await;

    let remove = home
        .with_key(
            &mallory_key,
            "DELETE",
            &format!("/api/items/{milk_id}"),
            None,
        )
        .await;
    let undo = home
        .with_key(
            &mallory_key,
            "POST",
            &format!("/api/activity/{change_id}/undo"),
            None,
        )
        .await;
    let still_there = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(
        (
            remove.status,
            undo.status,
            still_there.body[0]["name"].clone()
        ),
        (StatusCode::NOT_FOUND, StatusCode::NOT_FOUND, json!("Milk"))
    );
}

#[tokio::test]
async fn the_people_list_shows_roles_and_never_keys() {
    let home = TestHome::set_up().await;
    home.invite_sam().await;

    let reply = home
        .alex
        .in_household(&home.household_id, "GET", "/api/members", None)
        .await;

    assert_eq!(
        (
            reply.body[0]["role"].clone(),
            reply.body[1]["role"].clone(),
            reply.text.contains(&home.alex_key)
        ),
        (json!("owner"), json!("member"), false)
    );
}

#[tokio::test]
async fn people_who_left_are_not_in_the_people_list() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;
    sam.in_household(&home.household_id, "POST", "/api/household/leave", None)
        .await;

    let reply = home
        .alex
        .in_household(&home.household_id, "GET", "/api/members", None)
        .await;

    assert_eq!(reply.body.as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn an_account_can_start_at_most_ten_households() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;
    for number in 1..=10 {
        alex.starts_household(&format!("Place {number}")).await;
    }

    let eleventh = alex
        .send("POST", "/api/households", Some(json!({"name": "Place 11"})))
        .await;

    assert_eq!(eleventh.status, StatusCode::CONFLICT);
}
