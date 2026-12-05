mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_free_copy_of_coordinate_says_billing_is_off() {
    let home = TestHome::set_up().await;

    let reply = home.as_alex("GET", "/api/billing", None).await;

    assert_eq!(reply.body, json!({"billing": "off"}));
}

#[tokio::test]
async fn a_free_copy_never_runs_out_of_trial() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let home = TestHome::set_up_on(app_with_clock(&clock).await).await;
    clock.move_on(chrono::Duration::days(400));

    let reply = home
        .as_alex(
            "POST",
            "/api/chores",
            Some(json!({"title": "Water the plants"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text);
}

#[tokio::test]
async fn a_new_household_gets_thirty_days_free() {
    let home = BillingHome::set_up().await;

    let plan = home.plan().await;

    assert_eq!(plan["billing"], json!("on"));
    assert_eq!(plan["state"], json!("trial"));
    assert_eq!(plan["trial_days_left"], json!(30));
    assert_eq!(plan["trial_ends_at"], json!("2027-01-04T08:00:00"));
    assert_eq!(plan["can_change_things"], json!(true));
}

#[tokio::test]
async fn the_plan_lists_both_prices_in_australian_cents() {
    let home = BillingHome::set_up().await;

    let plan = home.plan().await;

    assert_eq!(
        plan["prices"],
        json!([
            {"plan": "yearly", "cents": 4900, "every": "year"},
            {"plan": "monthly", "cents": 499, "every": "month"}
        ])
    );
}

#[tokio::test]
async fn an_owner_can_manage_the_plan_and_a_member_cannot() {
    let home = BillingHome::set_up().await;
    let sam = home.sam_joins().await;

    let alex_sees = home.plan().await;
    let sam_sees = sam
        .in_household(&home.home.household_id, "GET", "/api/billing", None)
        .await
        .body;

    assert_eq!(alex_sees["can_manage"], json!(true));
    assert_eq!(sam_sees["can_manage"], json!(false));
    assert_eq!(sam_sees["owners"], json!(["Alex"]));
}

#[tokio::test]
async fn after_the_trial_the_household_is_look_only() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(30).await;

    let plan = home.plan().await;
    let adding = home.add_a_chore_on_the_dashboard().await;

    assert_eq!(plan["state"], json!("ended"));
    assert_eq!(plan["can_change_things"], json!(false));
    assert_eq!(adding.status, StatusCode::PAYMENT_REQUIRED);
    assert_eq!(adding.body["code"], json!("choose_a_plan"));
}

#[tokio::test]
async fn a_member_is_told_who_can_choose_a_plan() {
    let mut home = BillingHome::set_up().await;
    home.sam_joins().await;
    home.days_pass(31).await;
    let sam = Person::signs_in(&home.home.app, "Sam").await;

    let adding = sam
        .in_household(
            &home.home.household_id,
            "POST",
            "/api/chores",
            Some(json!({"title": "Water the plants"})),
        )
        .await;

    assert_eq!(adding.status, StatusCode::PAYMENT_REQUIRED);
    assert!(
        adding.body["error"]
            .as_str()
            .expect("words")
            .contains("Ask Alex"),
        "{}",
        adding.text
    );
}

#[tokio::test]
async fn look_only_still_lets_people_read_their_things() {
    let mut home = BillingHome::set_up().await;
    home.add_a_chore_on_the_dashboard().await;
    home.days_pass(31).await;

    let chores = home.alex_sees("GET", "/api/chores", None).await;

    assert_eq!(chores.status, StatusCode::OK);
}

#[tokio::test]
async fn look_only_still_lets_someone_leave() {
    let mut home = BillingHome::set_up().await;
    home.sam_joins().await;
    home.days_pass(31).await;
    let sam = Person::signs_in(&home.home.app, "Sam").await;

    let leaving = sam
        .in_household(
            &home.home.household_id,
            "POST",
            "/api/household/leave",
            None,
        )
        .await;

    assert!(leaving.status.is_success(), "{}", leaving.text);
}

#[tokio::test]
async fn look_only_still_lets_an_owner_start_paying() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(31).await;

    let choosing = home.alex_chooses("monthly").await;

    assert_eq!(choosing.status, StatusCode::OK, "{}", choosing.text);
}

#[tokio::test]
async fn a_persons_second_household_starts_without_a_free_trial() {
    let home = BillingHome::set_up().await;
    let second = home.home.alex.starts_household("Beach house").await;

    let plan = home
        .home
        .alex
        .in_household(&second.id, "GET", "/api/billing", None)
        .await
        .body;

    assert_eq!(plan["state"], json!("ended"));
    assert_eq!(plan["had_trial"], json!(false));
}

#[tokio::test]
async fn someone_new_starting_a_household_gets_their_own_trial() {
    let home = BillingHome::set_up().await;
    let sam = home.sam_joins().await;
    let sams_own = sam.starts_household("Sam's flat").await;

    let plan = sam
        .in_household(&sams_own.id, "GET", "/api/billing", None)
        .await
        .body;

    assert_eq!(plan["state"], json!("trial"));
}

#[tokio::test]
async fn a_paid_household_can_change_things_after_the_trial() {
    let mut home = BillingHome::set_up().await;
    home.alex_pays_for("active", YEARLY_PRICE).await;
    home.days_pass(40).await;

    let adding = home.add_a_chore_on_the_dashboard().await;
    let plan = home.plan().await;

    assert_eq!(adding.status, StatusCode::CREATED, "{}", adding.text);
    assert_eq!(plan["state"], json!("paid"));
    assert_eq!(plan["plan"], json!("yearly"));
}

#[tokio::test]
async fn the_plan_says_whether_anyone_has_ever_paid() {
    let home = BillingHome::set_up().await;
    let before = home.plan().await;
    home.alex_pays_for("canceled", MONTHLY_PRICE).await;

    let after = home.plan().await;

    assert_eq!(before["ever_paid"], json!(false));
    assert_eq!(after["ever_paid"], json!(true));
}

#[tokio::test]
async fn look_only_still_lets_someone_disconnect_an_ai_app() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(31).await;

    let disconnecting = home
        .alex_sees("DELETE", "/api/oauth/connections/no-such-app", None)
        .await;

    assert_ne!(
        disconnecting.status,
        StatusCode::PAYMENT_REQUIRED,
        "{}",
        disconnecting.text
    );
}

#[tokio::test]
async fn a_household_from_before_billing_gets_its_thirty_days_from_when_billing_starts() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let database = Database::in_memory().await.expect("database");
    let free = coordinate::app::router_for(
        coordinate::coordinate::Coordinate::start(database.clone(), clock.clone())
            .await
            .expect("starts"),
    );
    let before = TestHome::set_up_on(free).await;
    clock.move_on(chrono::Duration::days(60));
    let hosted = app_with_billing_on(database, &clock, &FakeStripe::default()).await;
    let alex = Person::signs_in(&hosted, "Alex").await;

    let plan = alex
        .in_household(&before.household_id, "GET", "/api/billing", None)
        .await
        .body;

    assert_eq!(plan["state"], json!("trial"));
    assert_eq!(plan["trial_days_left"], json!(30));
}
