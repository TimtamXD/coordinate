mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_household_still_being_paid_for_cant_be_deleted() {
    let home = BillingHome::set_up().await;
    home.alex_pays_for("active", MONTHLY_PRICE).await;

    let deleting = home
        .alex_sees(
            "DELETE",
            "/api/household",
            Some(json!({"name": "Our place"})),
        )
        .await;

    assert_eq!(deleting.status, StatusCode::CONFLICT);
    assert!(
        deleting.text.contains("Manage billing"),
        "{}",
        deleting.text
    );
}

#[tokio::test]
async fn a_household_whose_plan_is_cancelled_can_be_deleted() {
    let home = BillingHome::set_up().await;
    home.alex_pays_for("canceled", MONTHLY_PRICE).await;

    let deleting = home
        .alex_sees(
            "DELETE",
            "/api/household",
            Some(json!({"name": "Our place"})),
        )
        .await;

    assert!(deleting.status.is_success(), "{}", deleting.text);
}

#[tokio::test]
async fn an_account_still_paying_for_its_own_household_cant_be_deleted() {
    let home = BillingHome::set_up().await;
    home.alex_pays_for("active", YEARLY_PRICE).await;

    let deleting = home
        .home
        .alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD})),
        )
        .await;

    assert_eq!(deleting.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn an_agent_cant_delete_a_household_still_being_paid_for() {
    let home = BillingHome::set_up().await;
    home.alex_pays_for("active", YEARLY_PRICE).await;

    let deleting = home
        .home
        .alex_agent_uses("delete_household", json!({"confirm_name": "Our place"}))
        .await;

    assert!(deleting.is_error);
    assert!(
        deleting.text.contains("Manage billing"),
        "{}",
        deleting.text
    );
}
