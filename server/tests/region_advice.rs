mod support;

use coordinate::hosting::region::region_advice;
use support::*;

const TOKYO_DATABASE: &str = "libsql://coordinate-db-tim.aws-ap-northeast-1.turso.io";
const SYDNEY_DATABASE: &str = "libsql://coordinate-db-tim.aws-ap-southeast-2.turso.io";

#[test]
fn a_server_in_washington_with_a_database_in_tokyo_is_told_to_move_to_tokyo() {
    let advice = region_advice(TOKYO_DATABASE, "iad1").expect("advice to move");

    assert_eq!(
        (
            advice.runs_in.as_str(),
            advice.database_in.as_str(),
            advice.move_to.as_str(),
            advice.move_to_code.as_str()
        ),
        ("Washington DC", "Tokyo", "Tokyo", "hnd1")
    );
}

#[test]
fn a_server_already_next_to_its_database_gets_no_advice() {
    assert!(region_advice(SYDNEY_DATABASE, "syd1").is_none());
}

#[test]
fn a_database_address_without_a_known_region_gets_no_advice() {
    assert!(region_advice("libsql://my-own-server.example.com", "iad1").is_none());
    assert!(region_advice("file:/data/household.db", "iad1").is_none());
}

#[test]
fn an_unknown_server_region_still_names_where_to_move() {
    let advice = region_advice(TOKYO_DATABASE, "zzz9").expect("advice to move");

    assert_eq!(
        (advice.runs_in.as_str(), advice.move_to_code.as_str()),
        ("zzz9", "hnd1")
    );
}

#[tokio::test]
async fn a_copy_at_home_never_shows_server_region_advice() {
    let home = TestHome::set_up().await;

    let advice = home
        .alex
        .in_household(&home.household_id, "GET", "/api/hosting/region", None)
        .await;

    assert_eq!(advice.status.as_u16(), 200);
    assert!(advice.body.is_null());
}
