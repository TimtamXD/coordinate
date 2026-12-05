mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_read_notifications_without_clearing_its_persons_bell() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("Take the bins out").await;

    let read = home.sam_agent_uses("read_notifications", json!({})).await;
    let inbox = home
        .as_sam("GET", "/api/notifications/inbox", None)
        .await
        .body;

    assert_eq!(
        (
            text_at(&read.json()["items"][0], &["title"]),
            inbox["new_count"].clone()
        ),
        ("Take the bins out".to_string(), json!(1))
    );
}

#[tokio::test]
async fn an_agent_can_mark_notifications_seen() {
    let home = PingHome::set_up().await;
    home.alex_pings_sam("Take the bins out").await;

    home.sam_agent_uses("mark_notifications_seen", json!({}))
        .await;
    let inbox = home
        .as_sam("GET", "/api/notifications/inbox", None)
        .await
        .body;

    assert_eq!(inbox["new_count"], json!(0));
}
