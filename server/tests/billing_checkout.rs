mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn choosing_yearly_opens_stripes_page_for_the_yearly_price() {
    let home = BillingHome::set_up().await;

    let reply = home.alex_chooses("yearly").await;

    assert_eq!(reply.body["url"], json!(CHECKOUT_PAGE));
    assert_eq!(home.stripe.checkouts()[0].price_id, YEARLY_PRICE);
}

#[tokio::test]
async fn checkout_is_tied_to_the_household_and_comes_back_to_plan_and_billing() {
    let home = BillingHome::set_up().await;

    home.alex_chooses("monthly").await;

    let checkout = &home.stripe.checkouts()[0];
    assert_eq!(checkout.household_id, home.home.household_id);
    assert_eq!(checkout.price_id, MONTHLY_PRICE);
    assert_eq!(
        checkout.success_url,
        format!("{BILLING_SITE}/billing?checkout=done")
    );
    assert_eq!(
        checkout.cancel_url,
        format!("{BILLING_SITE}/billing?checkout=left")
    );
    assert_eq!(checkout.customer_email.as_deref(), Some("alex@example.com"));
}

#[tokio::test]
async fn paying_during_the_trial_keeps_the_trial_end_date() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(7).await;

    home.alex_chooses("yearly").await;

    assert_eq!(
        home.stripe.checkouts()[0].trial_ends_at,
        Some(unix("2027-01-04 08:00"))
    );
}

#[tokio::test]
async fn paying_after_the_trial_charges_today() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(35).await;

    home.alex_chooses("yearly").await;

    assert_eq!(home.stripe.checkouts()[0].trial_ends_at, None);
}

#[tokio::test]
async fn a_member_cannot_start_paying() {
    let home = BillingHome::set_up().await;
    let sam = home.sam_joins().await;

    let reply = sam
        .in_household(
            &home.home.household_id,
            "POST",
            "/api/billing/checkout",
            Some(json!({"plan": "yearly"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    assert!(home.stripe.checkouts().is_empty());
}

#[tokio::test]
async fn an_unknown_plan_is_refused() {
    let home = BillingHome::set_up().await;

    let reply = home.alex_chooses("weekly").await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_household_already_paying_is_sent_to_manage_billing_instead() {
    let home = BillingHome::set_up().await;
    home.alex_pays_for("active", MONTHLY_PRICE).await;

    let reply = home.alex_chooses("yearly").await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert!(home.stripe.checkouts().is_empty());
}

#[tokio::test]
async fn when_stripe_cant_be_reached_nothing_is_charged_and_it_says_so() {
    let home = BillingHome::set_up().await;
    home.stripe.goes_down();

    let reply = home.alex_chooses("yearly").await;

    assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(reply.text.contains("Nothing was charged"), "{}", reply.text);
}

#[tokio::test]
async fn manage_billing_opens_stripes_page_for_the_households_customer() {
    let home = BillingHome::set_up().await;
    home.stripe_says(checkout_finished(&home.home.household_id))
        .await;

    let reply = home.alex_sees("POST", "/api/billing/manage", None).await;

    assert_eq!(reply.body["url"], json!(PORTAL_PAGE));
    let portal = &home.stripe.portals()[0];
    assert_eq!(portal.customer_id, "cus_1");
    assert_eq!(portal.return_url, format!("{BILLING_SITE}/billing"));
}

#[tokio::test]
async fn manage_billing_before_any_plan_asks_to_choose_one_first() {
    let home = BillingHome::set_up().await;

    let reply = home.alex_sees("POST", "/api/billing/manage", None).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(reply.text.contains("Choose a plan first"), "{}", reply.text);
}

#[tokio::test]
async fn a_free_copy_has_no_checkout() {
    let home = TestHome::set_up().await;

    let reply = home
        .alex
        .in_household(
            &home.household_id,
            "POST",
            "/api/billing/checkout",
            Some(json!({"plan": "yearly"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn trying_again_once_the_trial_is_too_short_for_stripe_is_a_new_request_to_stripe() {
    let mut home = BillingHome::set_up_at("2026-12-05 08:30").await;
    home.days_pass(27).await;
    home.clock.move_on(chrono::Duration::minutes(23 * 60 + 40));
    home.alex_chooses("monthly").await;
    home.clock.move_on(chrono::Duration::minutes(40));

    home.alex_chooses("monthly").await;

    let checkouts = home.stripe.checkouts();
    assert_ne!(checkouts[0].trial_ends_at, checkouts[1].trial_ends_at);
    assert_ne!(checkouts[0].idempotency_key, checkouts[1].idempotency_key);
}
