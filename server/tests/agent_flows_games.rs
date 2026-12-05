mod support;

use axum::http::StatusCode;
use chrono::Local;
use serde_json::{Value, json};
use support::*;

fn sticker<'progress>(progress: &'progress Value, key: &str) -> &'progress Value {
    progress["stickers"]
        .as_array()
        .and_then(|stickers| stickers.iter().find(|sticker| sticker["key"] == key))
        .expect("sticker listed")
}

fn later_today() -> String {
    format!("{}T23:30:00", Local::now().date_naive())
}

async fn tick_a_chore(home: &TestHome, minutes: u32) -> String {
    let chore = home
        .alex_agent_uses(
            "add_chore",
            json!({"title": "Water the plants", "starts_at": later_today(), "minutes": minutes}),
        )
        .await;
    let chore_id = chore.field(&["id"]);
    home.alex_agent_uses("tick_off_chore", json!({"chore_id": chore_id}))
        .await;
    chore_id
}

async fn progress(home: &TestHome) -> Value {
    home.alex_agent_uses("read_progress", json!({}))
        .await
        .json()
}

#[tokio::test]
async fn a_new_household_starts_with_no_streak_a_starting_goal_and_a_locked_sticker_book() {
    let home = TestHome::set_up().await;

    let progress = progress(&home).await;

    assert_eq!(progress["streak"]["days_in_a_row"], json!(0));
    assert_eq!(progress["team_goal"]["goal_minutes"], json!(120));
    assert_eq!(progress["team_goal"]["minutes_done"], json!(0));
    assert!(
        progress["stickers"]
            .as_array()
            .expect("stickers")
            .iter()
            .all(|sticker| sticker["earned_at"].is_null())
    );
    assert_eq!(progress["games_shown"], json!(true));
}

#[tokio::test]
async fn an_agent_ticking_off_a_chore_starts_the_streak_fills_the_goal_and_earns_a_sticker() {
    let home = TestHome::set_up().await;

    tick_a_chore(&home, 25).await;
    let progress = progress(&home).await;

    assert_eq!(progress["streak"]["days_in_a_row"], json!(1));
    assert_eq!(progress["team_goal"]["minutes_done"], json!(25));
    assert!(!sticker(&progress, "first_chore")["earned_at"].is_null());
}

#[tokio::test]
async fn an_agent_can_set_the_treat_and_the_person_sees_it_on_the_dashboard() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses(
            "set_team_goal",
            json!({"treat": "Takeaway Friday", "goal_minutes": 240}),
        )
        .await;
    let dashboard = home
        .alex
        .visit()
        .in_household(&home.household_id)
        .send("GET", "/api/progress", None)
        .await;

    assert!(!answer.is_error, "{}", answer.text);
    assert_eq!(
        dashboard.body["team_goal"]["treat"],
        json!("Takeaway Friday")
    );
    assert_eq!(dashboard.body["team_goal"]["goal_minutes"], json!(240));
}

#[tokio::test]
async fn a_treat_without_a_name_or_a_silly_goal_is_turned_down_with_a_reason() {
    let home = TestHome::set_up().await;

    let nameless = home
        .alex_agent_uses("set_team_goal", json!({"treat": " ", "goal_minutes": 240}))
        .await;
    let tiny = home
        .alex_agent_uses(
            "set_team_goal",
            json!({"treat": "Pizza", "goal_minutes": 5}),
        )
        .await;

    assert!(
        nameless.is_error && nameless.text.contains("name"),
        "{}",
        nameless.text
    );
    assert!(
        tiny.is_error && tiny.text.contains("between 15 and 1200"),
        "{}",
        tiny.text
    );
}

#[tokio::test]
async fn reaching_the_goal_earns_the_treat_and_undoing_later_never_takes_it_back() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses(
        "set_team_goal",
        json!({"treat": "Pizza night", "goal_minutes": 15}),
    )
    .await;
    tick_a_chore(&home, 20).await;
    let earned = progress(&home).await;
    let change_id = home
        .alex_agent_uses("recent_changes", json!({}))
        .await
        .json()[0]["id"]
        .clone();

    home.alex_agent_uses("undo_change", json!({"change_id": change_id}))
        .await;
    let after_undo = progress(&home).await;

    assert!(!earned["team_goal"]["earned_at"].is_null());
    assert!(!after_undo["team_goal"]["earned_at"].is_null());
    assert!(!sticker(&after_undo, "treat_earned")["earned_at"].is_null());
    assert!(!sticker(&after_undo, "first_chore")["earned_at"].is_null());
}

#[tokio::test]
async fn progress_never_says_who_did_what() {
    let home = TestHome::set_up().await;
    tick_a_chore(&home, 20).await;

    let text = home.alex_agent_uses("read_progress", json!({})).await.text;

    assert!(
        !text.contains(&home.alex_id) && !text.contains("Alex"),
        "{text}"
    );
}

#[tokio::test]
async fn a_person_can_hide_the_games_and_their_agent_is_told() {
    let home = TestHome::set_up().await;

    let reply = home
        .alex
        .visit()
        .in_household(&home.household_id)
        .send("PUT", "/api/games-shown", Some(json!({"shown": false})))
        .await;
    let progress = progress(&home).await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(progress["games_shown"], json!(false));
}

#[tokio::test]
async fn an_agent_can_hide_or_show_the_games_for_its_person() {
    let home = TestHome::set_up().await;

    home.alex_agent_uses("show_games", json!({"shown": false}))
        .await;
    let hidden = progress(&home).await;
    home.alex_agent_uses("show_games", json!({"shown": true}))
        .await;
    let shown = progress(&home).await;

    assert_eq!(
        (hidden["games_shown"].clone(), shown["games_shown"].clone()),
        (json!(false), json!(true))
    );
}
