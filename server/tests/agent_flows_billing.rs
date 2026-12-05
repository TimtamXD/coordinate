mod support;

use serde_json::json;
use support::*;

async fn sams_agent(home: &BillingHome) -> String {
    let sam = home.sam_joins().await;
    sam.new_agent_key(&home.home.household_id).await
}

#[tokio::test]
async fn an_agent_can_read_the_plan_and_start_paying_for_its_owner() {
    let home = BillingHome::set_up().await;

    let plan = home.home.alex_agent_uses("read_billing", json!({})).await;
    let checkout = home
        .home
        .alex_agent_uses("start_checkout", json!({"plan": "yearly"}))
        .await;

    assert_eq!(plan.json()["state"], json!("trial"));
    assert_eq!(checkout.json()["url"], json!(CHECKOUT_PAGE));
    assert_eq!(home.stripe.checkouts()[0].price_id, YEARLY_PRICE);
}

#[tokio::test]
async fn an_agent_can_open_manage_billing_for_a_paying_owner() {
    let home = BillingHome::set_up().await;
    home.stripe_says(checkout_finished(&home.home.household_id))
        .await;

    let manage = home.home.alex_agent_uses("manage_billing", json!({})).await;

    assert_eq!(manage.json()["url"], json!(PORTAL_PAGE));
}

#[tokio::test]
async fn a_members_agent_is_told_only_the_owner_can_choose_a_plan() {
    let home = BillingHome::set_up().await;
    let key = sams_agent(&home).await;

    let answer = agent_uses(
        &home.home.app,
        &key,
        "start_checkout",
        json!({"plan": "yearly"}),
    )
    .await;

    assert!(answer.is_error);
    assert!(answer.text.contains("owner"), "{}", answer.text);
}

#[tokio::test]
async fn after_the_trial_an_agent_can_read_but_not_change_things() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(31).await;

    let reading = home.home.alex_agent_uses("list_chores", json!({})).await;
    let adding = home
        .home
        .alex_agent_uses("add_chore", json!({"title": "Water the plants"}))
        .await;

    assert!(!reading.is_error, "{}", reading.text);
    assert!(adding.is_error);
    assert!(adding.text.contains("Choose a plan"), "{}", adding.text);
}

#[tokio::test]
async fn after_the_trial_an_agent_can_still_start_paying() {
    let mut home = BillingHome::set_up().await;
    home.days_pass(31).await;

    let checkout = home
        .home
        .alex_agent_uses("start_checkout", json!({"plan": "monthly"}))
        .await;

    assert_eq!(checkout.json()["url"], json!(CHECKOUT_PAGE));
}

#[tokio::test]
async fn a_free_copy_offers_agents_no_billing_tools() {
    let home = TestHome::set_up().await;

    let tools = send(
        &home.app,
        "POST",
        "/mcp",
        Some(&home.alex_key),
        Some(rpc("tools/list", json!({}))),
    )
    .await;

    assert!(!tools.text.contains("read_billing"));
}

#[tokio::test]
async fn an_agent_is_told_nothing_was_charged_when_stripe_cant_be_reached() {
    let home = BillingHome::set_up().await;
    home.stripe.goes_down();

    let checkout = home
        .home
        .alex_agent_uses("start_checkout", json!({"plan": "yearly"}))
        .await;

    assert!(checkout.is_error);
    assert!(
        checkout.text.contains("Nothing was charged"),
        "{}",
        checkout.text
    );
}
