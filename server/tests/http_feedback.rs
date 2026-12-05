mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::{TestHome, fresh_app, send};

const DAILY_FEEDBACK_LIMIT: usize = 20;

fn idea(message: &str) -> Option<Value> {
    Some(json!({"kind": "idea", "message": message}))
}

async fn alex_sends(home: &TestHome, message: &str) -> support::Reply {
    home.as_alex("POST", "/api/feedback", idea(message)).await
}

#[tokio::test]
async fn sent_feedback_shows_in_your_own_list_with_its_kind_and_time() {
    let home = TestHome::set_up().await;

    alex_sends(&home, "Can chores repeat on weekdays only?").await;
    let reply = home.as_alex("GET", "/api/feedback", None).await;

    assert_eq!(
        (
            reply.body[0]["kind"].clone(),
            reply.body[0]["message"].clone(),
            reply.body[0]["sent_at"].clone(),
        ),
        (
            json!("idea"),
            json!("Can chores repeat on weekdays only?"),
            json!("2026-12-05T08:00:00")
        )
    );
}

#[tokio::test]
async fn your_newest_feedback_comes_first() {
    let home = TestHome::set_up().await;
    alex_sends(&home, "First thought").await;
    alex_sends(&home, "Second thought").await;

    let reply = home.as_alex("GET", "/api/feedback", None).await;

    assert_eq!(reply.body[0]["message"], json!("Second thought"));
}

#[tokio::test]
async fn sending_feedback_needs_a_key() {
    let home = TestHome::set_up().await;

    let reply = home.anonymous("POST", "/api/feedback", idea("Hello")).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reading_feedback_needs_a_key() {
    let app = fresh_app().await;

    let reply = send(&app, "GET", "/api/feedback", None, None).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn blank_feedback_is_refused() {
    let home = TestHome::set_up().await;

    let reply = alex_sends(&home, "   \n  ").await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn feedback_of_exactly_two_thousand_characters_is_accepted_even_with_emoji() {
    let home = TestHome::set_up().await;

    let reply = alex_sends(&home, &"🧺".repeat(2000)).await;

    assert_eq!(reply.status, StatusCode::CREATED);
}

#[tokio::test]
async fn feedback_over_two_thousand_characters_is_refused() {
    let home = TestHome::set_up().await;

    let reply = alex_sends(&home, &"a".repeat(2001)).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_refusal_does_not_repeat_the_feedback_back() {
    let home = TestHome::set_up().await;

    let reply = alex_sends(&home, &format!("secret-words {}", "a".repeat(2001))).await;

    assert!(!reply.text.contains("secret-words"));
}

#[tokio::test]
async fn an_unknown_kind_of_feedback_is_refused() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/api/feedback",
            Some(json!({"kind": "complaint", "message": "Hello"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn extra_details_beyond_kind_and_words_are_refused() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex(
            "POST",
            "/api/feedback",
            Some(json!({"kind": "idea", "message": "Hello", "member_id": "someone-else"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn hidden_control_and_direction_characters_are_removed_but_line_breaks_stay() {
    let home = TestHome::set_up().await;
    alex_sends(
        &home,
        "Bins\u{0007} go out\u{202E} on\u{200B} Monday\nthanks",
    )
    .await;

    let reply = home.as_alex("GET", "/api/feedback", None).await;

    assert_eq!(
        reply.body[0]["message"],
        json!("Bins go out on Monday\nthanks")
    );
}

#[tokio::test]
async fn feedback_that_is_only_hidden_characters_counts_as_blank() {
    let home = TestHome::set_up().await;

    let reply = alex_sends(&home, "\u{200B}\u{202E}\u{0007}").await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn people_in_the_same_home_cannot_see_each_others_feedback() {
    let home = TestHome::set_up().await;
    alex_sends(&home, "Alex's private thought").await;
    let (_sam_id, sam_key) = home.invite_sam().await;

    let reply = home.with_key(&sam_key, "GET", "/api/feedback", None).await;

    assert_eq!(reply.body, json!([]));
}

#[tokio::test]
async fn you_can_delete_your_own_feedback() {
    let home = TestHome::set_up().await;
    alex_sends(&home, "Changed my mind").await;
    let sent = home.as_alex("GET", "/api/feedback", None).await;
    let feedback_id = sent.body[0]["id"].as_str().expect("feedback id");

    home.as_alex("DELETE", &format!("/api/feedback/{feedback_id}"), None)
        .await;
    let reply = home.as_alex("GET", "/api/feedback", None).await;

    assert_eq!(reply.body, json!([]));
}

#[tokio::test]
async fn someone_else_cannot_delete_your_feedback() {
    let home = TestHome::set_up().await;
    alex_sends(&home, "Keep this").await;
    let sent = home.as_alex("GET", "/api/feedback", None).await;
    let feedback_id = sent.body[0]["id"].as_str().expect("feedback id");
    let (_sam_id, sam_key) = home.invite_sam().await;

    let refusal = home
        .with_key(
            &sam_key,
            "DELETE",
            &format!("/api/feedback/{feedback_id}"),
            None,
        )
        .await;
    let still_there = home.as_alex("GET", "/api/feedback", None).await;

    assert_eq!(
        (refusal.status, still_there.body[0]["message"].clone()),
        (StatusCode::NOT_FOUND, json!("Keep this"))
    );
}

#[tokio::test]
async fn one_person_can_send_twenty_pieces_of_feedback_a_day_and_no_more() {
    let home = TestHome::set_up().await;
    for number in 0..DAILY_FEEDBACK_LIMIT {
        alex_sends(&home, &format!("Thought {number}")).await;
    }

    let reply = alex_sends(&home, "One too many").await;

    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn a_very_large_request_is_turned_away_before_it_is_read() {
    let home = TestHome::set_up().await;

    let reply = alex_sends(&home, &"a".repeat(100_000)).await;

    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn word_joiners_and_arabic_direction_marks_are_removed_too() {
    let home = TestHome::set_up().await;
    alex_sends(&home, "Bins\u{2060} out\u{061C} Monday\u{206A}").await;

    let reply = home.as_alex("GET", "/api/feedback", None).await;

    assert_eq!(reply.body[0]["message"], json!("Bins out Monday"));
}
