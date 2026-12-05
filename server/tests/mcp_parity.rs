mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_remove_a_chore() {
    let home = TestHome::set_up().await;
    let chore = home
        .alex_agent_uses("add_chore", json!({"title": "Water the plants"}))
        .await;

    let answer = home
        .alex_agent_uses("remove_chore", json!({"chore_id": chore.field(&["id"])}))
        .await;
    let chores = home.alex_agent_uses("list_chores", json!({})).await;

    assert_eq!((answer.is_error, chores.json()), (false, json!([])));
}

#[tokio::test]
async fn an_agent_can_remove_an_item_from_the_fridge() {
    let home = TestHome::set_up().await;
    let item = home.alex_agent_uses("add_item", milk()).await;

    let answer = home
        .alex_agent_uses("remove_item", json!({"item_id": item.field(&["id"])}))
        .await;
    let fridge = home
        .alex_agent_uses("list_inventory", json!({"place": "fridge"}))
        .await;

    assert_eq!((answer.is_error, fridge.json()), (false, json!([])));
}

#[tokio::test]
async fn an_agent_can_read_the_conversation_notes_in_the_inbox() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses(
        "post_conversation_note",
        json!({"transcript": "We're out of eggs", "summary": "Buy eggs"}),
    )
    .await;

    let answer = home
        .alex_agent_uses("list_conversation_notes", json!({}))
        .await;

    assert_eq!(answer.json()[0]["summary"], json!("Buy eggs"));
}

#[tokio::test]
async fn an_agent_can_send_feedback_see_it_and_delete_it() {
    let home = TestHome::set_up().await;
    let sent = home
        .alex_agent_uses(
            "send_feedback",
            json!({"kind": "idea", "message": "A weekly summary would help"}),
        )
        .await;
    let listed = home.alex_agent_uses("list_my_feedback", json!({})).await;
    let feedback_id = text_at(&listed.json()[0], &["id"]);

    home.alex_agent_uses("delete_my_feedback", json!({"feedback_id": feedback_id}))
        .await;
    let afterwards = home.alex_agent_uses("list_my_feedback", json!({})).await;

    assert_eq!((sent.is_error, afterwards.json()), (false, json!([])));
}

#[tokio::test]
async fn an_agent_learns_its_persons_calendar_link() {
    let home = TestHome::set_up().await;

    let answer = home.alex_agent_uses("who_am_i", json!({})).await;

    assert!(answer.field(&["calendar_path"]).ends_with(".ics"));
}
