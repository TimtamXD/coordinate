mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

#[tokio::test]
async fn agent_keys_from_version_0_1_keep_working() {
    let (app, _folder) = app_on_home_from_version_0_1().await;

    let items = send(&app, "GET", "/api/items", Some(ALEX_OLD_KEY), None).await;

    assert_eq!(names(&items.body), vec![json!("Milk")]);
}

#[tokio::test]
async fn keys_from_version_0_1_are_no_longer_stored_readably() {
    let (_app, folder) = app_on_home_from_version_0_1().await;

    let raw = std::fs::read(folder.path().join("household.db")).expect("file");
    let wal = std::fs::read(folder.path().join("household.db-wal")).unwrap_or_default();
    let everything = String::from_utf8_lossy(&[raw, wal].concat()).to_string();

    assert!(!everything.contains(ALEX_OLD_KEY) && !everything.contains(SAM_OLD_KEY));
}

#[tokio::test]
async fn the_computer_running_coordinate_is_offered_the_home_to_claim() {
    let (app, _folder) = app_on_home_from_version_0_1().await;

    let status = Visit::new(&app).send("GET", "/api/status", None).await;

    assert_eq!(
        (
            status.body["home_from_before_accounts"]["name"].clone(),
            names(&status.body["home_from_before_accounts"]["people"])
        ),
        (json!("Our place"), vec![json!("Alex"), json!("Sam")])
    );
}

#[tokio::test]
async fn nobody_on_the_internet_is_offered_the_home() {
    let (app, _folder) = app_on_home_from_version_0_1().await;

    let status = Visit::new(&app)
        .with_header("cf-connecting-ip", "203.0.113.7")
        .send("GET", "/api/status", None)
        .await;

    assert_eq!(status.body["home_from_before_accounts"], Value::Null);
}

#[tokio::test]
async fn claiming_the_home_makes_you_its_owner_and_keeps_its_fridge() {
    let (app, _folder) = app_on_home_from_version_0_1().await;
    let alex = Person::signs_up(&app, "Alex").await;

    let claimed = alex
        .send(
            "POST",
            "/api/households/claim-from-before",
            Some(json!({"member_id": "alex-id"})),
        )
        .await;
    let household_id = text_at(&claimed.body, &["household", "id"]);
    let me = alex
        .in_household(&household_id, "GET", "/api/members/me", None)
        .await;
    let items = alex
        .in_household(&household_id, "GET", "/api/items", None)
        .await;

    assert_eq!(
        (
            claimed.body["join_code"].as_str().map(str::len),
            me.body["role"].clone(),
            names(&items.body)
        ),
        (Some(8), json!("owner"), vec![json!("Milk")])
    );
}

#[tokio::test]
async fn the_home_cannot_be_claimed_through_the_tunnel() {
    let (app, _folder) = app_on_home_from_version_0_1().await;
    let mallory = Person::signs_up(&app, "Mallory").await;

    let reply = mallory
        .visit()
        .with_header("cf-connecting-ip", "203.0.113.7")
        .send(
            "POST",
            "/api/households/claim-from-before",
            Some(json!({"member_id": "alex-id"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn once_claimed_the_home_is_no_longer_offered() {
    let (app, _folder) = app_on_home_from_version_0_1().await;
    let alex = Person::signs_up(&app, "Alex").await;
    alex.send(
        "POST",
        "/api/households/claim-from-before",
        Some(json!({"member_id": "alex-id"})),
    )
    .await;

    let status = Visit::new(&app).send("GET", "/api/status", None).await;

    assert_eq!(status.body["home_from_before_accounts"], Value::Null);
}

#[tokio::test]
async fn sam_joins_with_the_code_and_picks_sam_to_keep_sams_notes() {
    let (app, _folder) = app_on_home_from_version_0_1().await;
    let alex = Person::signs_up(&app, "Alex").await;
    let claimed = alex
        .send(
            "POST",
            "/api/households/claim-from-before",
            Some(json!({"member_id": "alex-id"})),
        )
        .await;
    let household_id = text_at(&claimed.body, &["household", "id"]);
    let sam = Person::signs_up(&app, "Sam").await;
    let joined = sam
        .joins_with(&text_at(&claimed.body, &["join_code"]))
        .await;

    sam.in_household(
        &household_id,
        "POST",
        "/api/members/me/claim",
        Some(json!({"member_id": "sam-id"})),
    )
    .await;
    let me = sam
        .in_household(&household_id, "GET", "/api/members/me", None)
        .await;
    let people = alex
        .in_household(&household_id, "GET", "/api/members", None)
        .await;

    assert_eq!(
        (
            names(&joined.body["unclaimed_people"]),
            me.body["id"].clone(),
            names(&people.body)
        ),
        (
            vec![json!("Sam")],
            json!("sam-id"),
            vec![json!("Alex"), json!("Sam")]
        )
    );
}
