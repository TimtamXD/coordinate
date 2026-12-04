mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::TestHome;

fn vacuum_saturday(assignee: &str) -> serde_json::Value {
    json!({"title": "Vacuum the lounge", "assignee_id": assignee, "cadence": "weekly", "minutes": 30, "starts_at": "2026-12-05T09:00:00"})
}

#[tokio::test]
async fn a_new_chore_shows_up_in_the_weeks_chores() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/chores", Some(vacuum_saturday(&home.alex_id)))
        .await;

    let reply = home
        .as_alex("GET", "/api/chores?from=2026-11-30&to=2026-12-06", None)
        .await;

    assert_eq!(reply.body[0]["title"], json!("Vacuum the lounge"));
}

#[tokio::test]
async fn chores_outside_the_week_are_left_out() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/chores", Some(vacuum_saturday(&home.alex_id)))
        .await;

    let reply = home
        .as_alex("GET", "/api/chores?from=2026-12-07&to=2026-12-13", None)
        .await;

    assert_eq!(reply.body, json!([]));
}

#[tokio::test]
async fn unplanned_chores_are_listed_with_any_week() {
    let home = TestHome::set_up().await;
    home.as_alex(
        "POST",
        "/api/chores",
        Some(json!({"title": "Clean the shower", "cadence": "fortnightly"})),
    )
    .await;

    let reply = home
        .as_alex("GET", "/api/chores?from=2026-12-07&to=2026-12-13", None)
        .await;

    assert_eq!(reply.body[0]["title"], json!("Clean the shower"));
}

#[tokio::test]
async fn a_chore_needs_a_title() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("POST", "/api/chores", Some(json!({"title": ""})))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_chore_cannot_go_to_someone_who_is_not_in_the_home() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("POST", "/api/chores", Some(vacuum_saturday("stranger")))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn finishing_a_weekly_chore_moves_it_to_next_week() {
    let home = TestHome::set_up().await;
    let created = home
        .as_alex("POST", "/api/chores", Some(vacuum_saturday(&home.alex_id)))
        .await;
    let chore_id = created.body["id"].as_str().expect("chore id");

    let reply = home
        .as_alex("POST", &format!("/api/chores/{chore_id}/done"), None)
        .await;

    assert_eq!(reply.body["starts_at"], json!("2026-12-12T09:00:00"));
}

#[tokio::test]
async fn finishing_a_one_off_chore_marks_it_done() {
    let home = TestHome::set_up().await;
    let created = home
        .as_alex(
            "POST",
            "/api/chores",
            Some(json!({"title": "Return the drill", "starts_at": "2026-12-05T10:00:00"})),
        )
        .await;
    let chore_id = created.body["id"].as_str().expect("chore id");

    let reply = home
        .as_alex("POST", &format!("/api/chores/{chore_id}/done"), None)
        .await;

    assert_eq!(reply.body["done_at"], json!("2026-12-05T08:00:00"));
}

#[tokio::test]
async fn moving_a_chore_to_sam_changes_who_does_it() {
    let home = TestHome::set_up().await;
    let (sam_id, _) = home.invite_sam().await;
    let created = home
        .as_alex("POST", "/api/chores", Some(vacuum_saturday(&home.alex_id)))
        .await;
    let chore_id = created.body["id"].as_str().expect("chore id");

    let reply = home
        .as_alex(
            "PATCH",
            &format!("/api/chores/{chore_id}"),
            Some(json!({"assignee_id": sam_id})),
        )
        .await;

    assert_eq!(reply.body["assignee_id"], json!(sam_id));
}

#[tokio::test]
async fn changing_a_chore_that_does_not_exist_says_not_found() {
    let home = TestHome::set_up().await;

    let reply = home.as_alex("POST", "/api/chores/missing/done", None).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_fair_share_adds_up_each_persons_week() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/chores", Some(vacuum_saturday(&home.alex_id)))
        .await;

    let reply = home
        .as_alex("GET", "/api/fair-share?from=2026-11-30&to=2026-12-06", None)
        .await;

    assert_eq!(
        reply.body,
        json!([{"member_id": home.alex_id, "chores": 1, "minutes": 30}])
    );
}

#[tokio::test]
async fn a_week_with_the_end_before_the_start_is_refused() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("GET", "/api/chores?from=2026-12-06&to=2026-11-30", None)
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn each_persons_calendar_link_lists_only_their_chores() {
    let home = TestHome::set_up().await;
    let (sam_id, _) = home.invite_sam().await;
    home.as_alex("POST", "/api/chores", Some(vacuum_saturday(&home.alex_id)))
        .await;
    home.as_alex(
        "POST",
        "/api/chores",
        Some(
            json!({"title": "Bins out", "assignee_id": sam_id, "starts_at": "2026-12-06T19:00:00"}),
        ),
    )
    .await;
    let me = home.as_alex("GET", "/api/members/me", None).await;
    let feed_path = me.body["calendar_path"]
        .as_str()
        .expect("calendar path")
        .to_string();

    let feed = home.anonymous("GET", &feed_path, None).await;

    assert_eq!(
        (
            feed.text.contains("Vacuum the lounge"),
            feed.text.contains("Bins out")
        ),
        (true, false)
    );
}

#[tokio::test]
async fn a_made_up_calendar_link_is_not_found() {
    let home = TestHome::set_up().await;

    let feed = home.anonymous("GET", "/calendar/guessed.ics", None).await;

    assert_eq!(feed.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_monthly_chore_on_the_31st_ticked_off_twice_is_back_on_the_31st_in_march() {
    let home = TestHome::set_up().await;
    let created = home
        .as_alex("POST", "/api/chores", Some(json!({"title": "Pay rent", "cadence": "monthly", "starts_at": "2027-01-31T09:00:00"})))
        .await;
    let chore_id = created.body["id"].as_str().expect("chore id");

    home.as_alex("POST", &format!("/api/chores/{chore_id}/done"), None)
        .await;
    let reply = home
        .as_alex("POST", &format!("/api/chores/{chore_id}/done"), None)
        .await;

    assert_eq!(reply.body["starts_at"], json!("2027-03-31T09:00:00"));
}
