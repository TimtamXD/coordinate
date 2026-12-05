mod support;

use serde_json::{Value, json};
use support::{TestHome, ToolAnswer};

async fn agent(home: &TestHome, tool: &str, arguments: Value) -> ToolAnswer {
    home.alex_agent_uses(tool, arguments).await
}

#[tokio::test]
async fn an_agent_can_add_a_chore_food_and_shopping_with_just_a_name() {
    let home = TestHome::set_up().await;

    agent(&home, "add_chore", json!({"title": "Clean the shower"})).await;
    agent(
        &home,
        "add_item",
        json!({"name": "Greek yoghurt", "place": "fridge"}),
    )
    .await;
    agent(
        &home,
        "add_to_shopping_list",
        json!({"name": "Dishwasher tablets"}),
    )
    .await;

    let chores = agent(&home, "list_chores", json!({})).await;
    let fridge = agent(&home, "list_inventory", json!({"place": "fridge"})).await;
    let shopping = agent(&home, "list_shopping", json!({})).await;
    assert!(chores.text.contains("Clean the shower"));
    assert_eq!(fridge.json()[0]["quantity"], json!(1.0));
    assert!(shopping.text.contains("Dishwasher tablets"));
}

#[tokio::test]
async fn an_agent_can_tick_off_the_shopping_list_and_undo_it() {
    let home = TestHome::set_up().await;
    let entry = agent(&home, "add_to_shopping_list", json!({"name": "Bin bags"}))
        .await
        .json();

    agent(&home, "mark_bought", json!({"entry_id": entry["id"]})).await;
    let after_buying = agent(&home, "list_shopping", json!({})).await;
    let changes = agent(&home, "recent_changes", json!({})).await.json();
    agent(&home, "undo_change", json!({"change_id": changes[0]["id"]})).await;
    let after_undo = agent(&home, "list_shopping", json!({})).await;

    assert!(!after_buying.text.contains("Bin bags"));
    assert!(after_undo.text.contains("Bin bags"));
}
