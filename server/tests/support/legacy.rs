use coordinate::platform::clock::FixedClock;
use coordinate::platform::location::DatabaseLocation;

use super::*;

pub const ALEX_OLD_KEY: &str = "alex0000000000000000000000000000000000000000000000000000000000ab";
pub const SAM_OLD_KEY: &str = "sam00000000000000000000000000000000000000000000000000000000000cd";
pub const HOME_FROM_VERSION_0_1: &str = r#"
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

pub async fn app_on_home_from_version_0_1() -> (Router, tempfile::TempDir) {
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

pub fn names(list: &Value) -> Vec<Value> {
    list.as_array()
        .map(|entries| entries.iter().map(|entry| entry["name"].clone()).collect())
        .unwrap_or_default()
}
