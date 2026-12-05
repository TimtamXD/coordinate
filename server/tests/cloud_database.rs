mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn a_brand_new_cloud_database_is_set_up_the_first_time_the_function_starts() {
    let database = CloudDatabase::empty().await;

    let app = database.function_starts().await;
    let status = Visit::new(&app).send("GET", "/api/status", None).await;

    assert!(status.status.is_success(), "status: {}", status.text);
}

#[tokio::test]
async fn two_copies_of_the_function_starting_together_on_an_empty_database_both_start() {
    let database = CloudDatabase::empty().await;

    let (first, second) = tokio::join!(
        coordinate::launch::cloud::cloud_app_at(&database.location),
        coordinate::launch::cloud::cloud_app_at(&database.location)
    );

    assert_eq!(
        (first.is_ok(), second.is_ok()),
        (true, true),
        "{:?} {:?}",
        first.err(),
        second.err()
    );
}

#[tokio::test]
async fn a_household_made_before_the_function_restarts_is_still_there_after() {
    let database = CloudDatabase::empty().await;
    let before_restart = database.function_starts().await;
    Person::signs_up(&before_restart, "Alex")
        .await
        .starts_household("Our place")
        .await;

    let after_restart = database.function_starts().await;
    let account = Person::signs_in(&after_restart, "Alex")
        .await
        .send("GET", "/api/account", None)
        .await;

    assert_eq!(account.body["households"][0]["name"], json!("Our place"));
}

#[tokio::test]
async fn a_home_from_version_0_1_moved_to_the_cloud_is_upgraded_and_its_agent_keys_keep_working() {
    let database = CloudDatabase::empty().await;
    database.already_holds(HOME_FROM_VERSION_0_1).await;

    let app = database.function_starts().await;
    let items = send(&app, "GET", "/api/items", Some(ALEX_OLD_KEY), None).await;

    assert_eq!(names(&items.body), vec![json!("Milk")]);
}

#[tokio::test]
async fn a_home_from_version_0_1_upgrades_on_a_database_that_checks_links_like_turso_does() {
    let folder = tempfile::tempdir().expect("folder");
    let database = libsql::Builder::new_local(folder.path().join("household.db"))
        .build()
        .await
        .expect("database");
    let connection = database.connect().expect("connection");
    connection
        .execute_batch(&format!("PRAGMA foreign_keys = ON;{HOME_FROM_VERSION_0_1}"))
        .await
        .expect("old home");

    let upgrade =
        coordinate::platform::migrations::bring_up_to_date(&connection, SATURDAY_MORNING).await;

    assert!(upgrade.is_ok(), "{:?}", upgrade.err());
}
