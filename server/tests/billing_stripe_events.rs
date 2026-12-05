mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_finished_checkout_turns_the_plan_on() {
    let home = BillingHome::set_up().await;
    home.stripe.has_subscription(subscription(
        "trialing",
        YEARLY_PRICE,
        &home.home.household_id,
    ));

    let reply = home
        .stripe_says(checkout_finished(&home.home.household_id))
        .await;

    let plan = home.plan().await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(plan["state"], json!("paid"));
    assert_eq!(plan["plan"], json!("yearly"));
    assert_eq!(plan["paid_until"], json!("2027-01-04T08:00:00"));
}

#[tokio::test]
async fn a_message_without_stripes_signature_changes_nothing() {
    let home = BillingHome::set_up().await;
    home.stripe.has_subscription(subscription(
        "active",
        YEARLY_PRICE,
        &home.home.household_id,
    ));
    let event = checkout_finished(&home.home.household_id).to_string();

    let reply = home.stripe_sends(&event, "t=1,v1=forged").await;

    assert!(reply.status.is_client_error(), "{}", reply.status);
    assert_eq!(home.plan().await["state"], json!("trial"));
}

#[tokio::test]
async fn the_plan_follows_stripe_not_the_message() {
    let home = BillingHome::set_up().await;
    home.stripe.has_subscription(subscription(
        "canceled",
        YEARLY_PRICE,
        &home.home.household_id,
    ));
    let mut claims_active = subscription_changed("sub_1");
    claims_active["data"]["object"]["status"] = json!("active");

    home.stripe_says(claims_active).await;

    assert_eq!(home.plan().await["state"], json!("trial"));
}

#[tokio::test]
async fn a_declined_renewal_shows_payment_failed_and_keeps_working() {
    let mut home = BillingHome::set_up().await;
    home.alex_pays_for("past_due", MONTHLY_PRICE).await;
    home.days_pass(40).await;

    let plan = home.plan().await;

    assert_eq!(plan["state"], json!("payment_failed"));
    assert_eq!(plan["can_change_things"], json!(true));
}

#[tokio::test]
async fn cancelling_shows_the_date_changes_stop() {
    let home = BillingHome::set_up().await;
    let mut cancelling = subscription("active", MONTHLY_PRICE, &home.home.household_id);
    cancelling.cancels_at_period_end = true;
    cancelling.period_ends_at = Some(unix("2027-02-04 08:00"));
    home.stripe.has_subscription(cancelling);

    home.stripe_says(subscription_changed("sub_1")).await;

    let plan = home.plan().await;
    assert_eq!(plan["state"], json!("cancelling"));
    assert_eq!(plan["paid_until"], json!("2027-02-04T08:00:00"));
}

#[tokio::test]
async fn a_plan_stripe_ends_makes_the_household_look_only() {
    let mut home = BillingHome::set_up().await;
    home.alex_pays_for("active", MONTHLY_PRICE).await;
    home.days_pass(40).await;
    home.alex_pays_for("canceled", MONTHLY_PRICE).await;

    let adding = home.add_a_chore_on_the_dashboard().await;

    assert_eq!(adding.status, StatusCode::PAYMENT_REQUIRED);
}

#[tokio::test]
async fn a_subscription_for_a_household_that_doesnt_exist_is_ignored() {
    let home = BillingHome::set_up().await;
    home.stripe
        .has_subscription(subscription("active", YEARLY_PRICE, "no-such-household"));

    let reply = home.stripe_says(subscription_changed("sub_1")).await;

    assert_eq!(reply.status, StatusCode::OK);
}

#[tokio::test]
async fn kinds_of_message_coordinate_doesnt_use_are_accepted_and_ignored() {
    let home = BillingHome::set_up().await;

    let reply = home
        .stripe_says(json!({"id": "evt_x", "type": "charge.refunded", "data": {"object": {}}}))
        .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(home.plan().await["state"], json!("trial"));
}

#[tokio::test]
async fn when_stripe_cant_be_asked_the_message_is_retried_later() {
    let home = BillingHome::set_up().await;
    home.stripe.goes_down();

    let reply = home.stripe_says(subscription_changed("sub_1")).await;

    assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn a_free_copy_has_no_stripe_address() {
    let home = TestHome::set_up().await;

    let reply = Visit::new(&home.app)
        .sent_by_another_site()
        .post_text(STRIPE_WEBHOOK, "{}")
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}
