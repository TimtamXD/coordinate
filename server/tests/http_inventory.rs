mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::TestHome;

fn milk_due_tomorrow() -> serde_json::Value {
    json!({"name": "Milk", "place": "fridge", "quantity": 1, "unit": "L", "use_by": "2026-12-06"})
}

fn a_dozen_eggs() -> serde_json::Value {
    json!({"name": "Eggs", "place": "fridge", "quantity": 12, "unit": "", "low_at": 4})
}

#[tokio::test]
async fn an_added_item_is_listed_in_its_place() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/items", Some(milk_due_tomorrow()))
        .await;

    let reply = home.as_alex("GET", "/api/items?place=fridge", None).await;

    assert_eq!(reply.body[0]["name"], json!("Milk"));
}

#[tokio::test]
async fn items_in_other_places_are_not_listed() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/items", Some(milk_due_tomorrow()))
        .await;

    let reply = home.as_alex("GET", "/api/items?place=pantry", None).await;

    assert_eq!(reply.body, json!([]));
}

#[tokio::test]
async fn milk_due_tomorrow_is_flagged_to_use_soon() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/items", Some(milk_due_tomorrow()))
        .await;

    let reply = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(reply.body[0]["freshness"], json!("use_soon"));
}

#[tokio::test]
async fn using_eight_of_twelve_eggs_leaves_four_and_flags_them_running_low() {
    let home = TestHome::set_up().await;
    let eggs = home
        .as_alex("POST", "/api/items", Some(a_dozen_eggs()))
        .await;
    let eggs_id = eggs.body["id"].as_str().expect("eggs id");

    let reply = home
        .as_alex(
            "POST",
            &format!("/api/items/{eggs_id}/adjust"),
            Some(json!({"change": -8})),
        )
        .await;

    assert_eq!(
        (
            reply.body["quantity"].clone(),
            reply.body["is_running_low"].clone()
        ),
        (json!(4.0), json!(true))
    );
}

#[tokio::test]
async fn an_amount_never_goes_below_zero() {
    let home = TestHome::set_up().await;
    let eggs = home
        .as_alex("POST", "/api/items", Some(a_dozen_eggs()))
        .await;
    let eggs_id = eggs.body["id"].as_str().expect("eggs id");

    let reply = home
        .as_alex(
            "POST",
            &format!("/api/items/{eggs_id}/adjust"),
            Some(json!({"change": -20})),
        )
        .await;

    assert_eq!(reply.body["quantity"], json!(0.0));
}

#[tokio::test]
async fn an_item_needs_a_name() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/api/items",
            Some(json!({"name": " ", "place": "fridge", "quantity": 1})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn an_item_cannot_start_with_a_negative_amount() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/api/items",
            Some(json!({"name": "Rice", "place": "pantry", "quantity": -1})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn an_unknown_place_is_refused() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/api/items",
            Some(json!({"name": "Rice", "place": "garage", "quantity": 1})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn needs_attention_lists_food_to_use_soon_and_things_running_low() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/items", Some(milk_due_tomorrow()))
        .await;
    home.as_alex(
        "POST",
        "/api/items",
        Some(json!({"name": "Rice", "place": "pantry", "quantity": 5, "unit": "kg"})),
    )
    .await;
    home.as_alex(
        "POST",
        "/api/items",
        Some(json!({"name": "Dish soap", "place": "house", "quantity": 1, "low_at": 1})),
    )
    .await;

    let reply = home.as_alex("GET", "/api/items/attention", None).await;

    let names: Vec<_> = reply
        .body
        .as_array()
        .expect("list")
        .iter()
        .map(|item| item["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("Milk"), json!("Dish soap")]);
}

#[tokio::test]
async fn shopping_list_items_can_be_added_and_ticked_off() {
    let home = TestHome::set_up().await;
    let added = home
        .as_alex("POST", "/api/shopping", Some(json!({"name": "Oat milk"})))
        .await;
    let entry_id = added.body["id"].as_str().expect("entry id");

    home.as_alex("POST", &format!("/api/shopping/{entry_id}/bought"), None)
        .await;
    let reply = home.as_alex("GET", "/api/shopping", None).await;

    assert_eq!(reply.body, json!([]));
}
