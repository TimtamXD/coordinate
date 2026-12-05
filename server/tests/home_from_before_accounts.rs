mod support;

use axum::http::StatusCode;
use coordinate::app::build_app;
use coordinate::platform::clock::FixedClock;
use coordinate::platform::database::Database;
use coordinate::platform::location::DatabaseLocation;
use serde_json::{Value, json};
use support::{Person, SATURDAY_MORNING, Visit, moment, send, text_at};

const ALEX_OLD_KEY: &str = "alex0000000000000000000000000000000000000000000000000000000000ab";
const SAM_OLD_KEY: &str = "sam00000000000000000000000000000000000000000000000000000000000cd";
const HOME_FROM_VERSION_0_1: &str = r#"
CREATE TABLE home (id INTEGER PRIMARY KEY CHECK (id = 1), name TEXT NOT NULL);
CREATE TABLE members (id TEXT PRIMARY KEY, name TEXT NOT NULL, colour TEXT NOT NULL, key TEXT NOT NULL UNIQUE, calendar_token TEXT NOT NULL UNIQUE, joined_at TEXT NOT NULL);
CREATE TABLE chores (id TEXT PRIMARY KEY, body TEXT NOT NULL);
CREATE TABLE items (id TEXT PRIMARY KEY, body TEXT NOT NULL);
CREATE TABLE shopping (id TEXT PRIMARY KEY, body TEXT NOT NULL);
CREATE TABLE notes (id TEXT PRIMARY KEY, member_id TEXT NOT NULL REFERENCES members(id), agent TEXT NOT NULL, transcript TEXT NOT NULL, summary TEXT NOT NULL, posted_at TEXT NOT NULL);
CREATE TABLE activity (id TEXT PRIMARY KEY, member_id TEXT NOT NULL REFERENCES members(id), agent TEXT, summary TEXT NOT NULL, record_kind TEXT NOT NULL, record_id TEXT NOT NULL, before_body TEXT, happened_at TEXT NOT NULL, undone_at TEXT);
INSERT INTO home (id, name) VALUES (1, 'Our place');
INSERT INTO members VALUES ('alex-id', 'Alex', 'sky', 'alex0000000000000000000000000000000000000000000000000000000000ab', 'alex-calendar', '2026-12-01 09:00:00');
INSERT INTO members VALUES ('sam-id', 'Sam', 'salmon', 'sam00000000000000000000000000000000000000000000000000000000000cd', 'sam-calendar', '2026-12-01 09:05:00');
INSERT INTO items VALUES ('milk-id', '{"id":"milk-id","name":"Milk","place":"fridge","quantity":1.0,"unit":"","use_by":null,"low_at":null,"added_by":"alex-id"}');
INSERT INTO notes VALUES ('note-id', 'sam-id', 'Claude', 'Sam does the bins on Tuesday', 'Bins', '2026-12-04 19:30:00');
"#;

async fn app_on_home_from_version_0_1() -> (axum::Router, tempfile::TempDir) {
    let folder = tempfile::tempdir().expect("folder");
    let file = folder.path().join("household.db");
    let old_file = libsql::Builder::new_local(&file)
        .build()
        .await
        .expect("file");
    old_file
        .connect()
        .expect("connection")
        .execute_batch(HOME_FROM_VERSION_0_1)
        .await
        .expect("old home");
    let database = Database::open(&DatabaseLocation::LocalFile(file))
        .await
        .expect("database");
    (
        build_app(database, FixedClock::at(moment(SATURDAY_MORNING))).await,
        folder,
    )
}

fn names(list: &Value) -> Vec<Value> {
    list.as_array()
        .map(|entries| entries.iter().map(|entry| entry["name"].clone()).collect())
        .unwrap_or_default()
}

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
