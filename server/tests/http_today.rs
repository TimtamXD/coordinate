mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn the_today_page_gets_everything_it_shows_in_one_request() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("add_item", milk()).await;
    home.alex_agent_uses(
        "post_conversation_note",
        json!({"transcript": "We're out of eggs", "summary": "Buy eggs"}),
    )
    .await;

    let today = home
        .alex
        .in_household(&home.household_id, "GET", "/api/today?day=2026-12-05", None)
        .await;

    assert_eq!(today.status.as_u16(), 200);
    assert_eq!(today.body["members"][0]["name"], json!("Alex"));
    assert_eq!(today.body["notes"][0]["summary"], json!("Buy eggs"));
    assert!(
        today.body["activity"]
            .as_array()
            .is_some_and(|entries| !entries.is_empty())
    );
    assert!(today.body["chores"].is_array());
    assert!(today.body["attention"].is_array());
    assert!(today.body["shopping"].is_array());
}

#[tokio::test]
async fn someone_signed_out_can_t_see_a_household_s_today() {
    let home = TestHome::set_up().await;

    let today = home
        .anonymous("GET", "/api/today?day=2026-12-05", None)
        .await;

    assert_eq!(today.status.as_u16(), 401);
}
