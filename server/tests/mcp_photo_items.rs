mod support;

use serde_json::json;
use support::{TestHome, call, tool_text};

#[tokio::test]
async fn an_agent_can_add_everything_from_a_fridge_photo_in_one_go() {
    let home = TestHome::set_up().await;
    let photo_items = json!({"items": [
        {"name": "Milk", "place": "fridge", "quantity": 2, "unit": "L", "use_by": "2026-12-09"},
        {"name": "Greek yoghurt", "place": "fridge", "use_by": "2026-12-14"},
        {"name": "Frozen peas", "place": "freezer", "quantity": 1, "unit": "bag"}
    ]});

    home.as_alex("POST", "/mcp", Some(call("add_items", photo_items)))
        .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    let names: Vec<_> = items
        .body
        .as_array()
        .expect("list")
        .iter()
        .map(|item| item["name"].clone())
        .collect();
    assert_eq!(
        names,
        vec![json!("Milk"), json!("Greek yoghurt"), json!("Frozen peas")]
    );
}

#[tokio::test]
async fn an_item_from_a_photo_without_a_count_is_counted_as_one() {
    let home = TestHome::set_up().await;

    home.as_alex(
        "POST",
        "/mcp",
        Some(call(
            "add_items",
            json!({"items": [{"name": "Greek yoghurt", "place": "fridge"}]}),
        )),
    )
    .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(items.body[0]["quantity"], json!(1.0));
}

#[tokio::test]
async fn one_bad_item_in_a_photo_batch_saves_nothing_and_says_which_one() {
    let home = TestHome::set_up().await;
    let batch =
        json!({"items": [{"name": "Milk", "place": "fridge"}, {"name": "", "place": "fridge"}]});

    let reply = home
        .as_alex("POST", "/mcp", Some(call("add_items", batch)))
        .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(
        (
            tool_text(&reply.body).contains("item 2"),
            items.body.clone()
        ),
        (true, json!([]))
    );
}
