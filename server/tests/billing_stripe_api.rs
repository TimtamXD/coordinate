mod support;

use coordinate::billing::model::CheckoutRequest;
use coordinate::billing::stripe_api::{checkout_form, subscription_address, subscription_from};
use serde_json::json;
use support::*;

fn yearly_checkout(trial_ends_at: Option<i64>, customer_id: Option<&str>) -> CheckoutRequest {
    CheckoutRequest {
        household_id: "household-1".into(),
        price_id: YEARLY_PRICE.into(),
        customer_id: customer_id.map(str::to_string),
        customer_email: Some("alex@example.com".into()),
        trial_ends_at,
        success_url: format!("{BILLING_SITE}/billing?checkout=done"),
        cancel_url: format!("{BILLING_SITE}/billing?checkout=left"),
        idempotency_key: "household-1-Yearly-2026120508".into(),
    }
}

fn field<'form>(form: &'form [(String, String)], name: &str) -> Option<&'form str> {
    form.iter()
        .find(|(field, _)| field == name)
        .map(|(_, value)| value.as_str())
}

#[test]
fn checkout_asks_stripe_for_one_subscription_tied_to_the_household() {
    let form = checkout_form(&yearly_checkout(None, None));

    assert_eq!(field(&form, "mode"), Some("subscription"));
    assert_eq!(field(&form, "line_items[0][price]"), Some(YEARLY_PRICE));
    assert_eq!(field(&form, "line_items[0][quantity]"), Some("1"));
    assert_eq!(field(&form, "client_reference_id"), Some("household-1"));
    assert_eq!(
        field(&form, "subscription_data[metadata][household_id]"),
        Some("household-1")
    );
}

#[test]
fn checkout_passes_the_trial_end_when_there_is_one() {
    let form = checkout_form(&yearly_checkout(Some(1_799_049_600), None));

    assert_eq!(
        field(&form, "subscription_data[trial_end]"),
        Some("1799049600")
    );
}

#[test]
fn checkout_without_a_trial_sends_no_trial_end() {
    let form = checkout_form(&yearly_checkout(None, None));

    assert_eq!(field(&form, "subscription_data[trial_end]"), None);
}

#[test]
fn a_returning_customer_is_reused_rather_than_asked_for_their_email_again() {
    let form = checkout_form(&yearly_checkout(None, Some("cus_1")));

    assert_eq!(field(&form, "customer"), Some("cus_1"));
    assert_eq!(field(&form, "customer_email"), None);
}

#[test]
fn a_new_customer_starts_with_the_owners_email() {
    let form = checkout_form(&yearly_checkout(None, None));

    assert_eq!(field(&form, "customer_email"), Some("alex@example.com"));
}

#[test]
fn checkout_leaves_payment_methods_to_stripe_so_apple_pay_can_show() {
    let form = checkout_form(&yearly_checkout(None, None));

    assert!(
        form.iter()
            .all(|(name, _)| !name.starts_with("payment_method_types"))
    );
}

#[test]
fn a_subscription_reads_the_period_end_from_its_item_in_newer_stripe_versions() {
    let answer = json!({
        "id": "sub_1", "customer": "cus_1", "status": "active", "cancel_at_period_end": false,
        "metadata": {"household_id": "household-1"},
        "items": {"data": [{"current_period_end": 1_799_049_600, "price": {"id": YEARLY_PRICE}}]}
    });

    let subscription = subscription_from(&answer).expect("readable");

    assert_eq!(subscription.period_ends_at, Some(1_799_049_600));
    assert_eq!(subscription.price_id.as_deref(), Some(YEARLY_PRICE));
    assert_eq!(subscription.household_id.as_deref(), Some("household-1"));
}

#[test]
fn a_subscription_reads_the_period_end_from_the_top_in_older_stripe_versions() {
    let answer = json!({
        "id": "sub_1", "customer": "cus_1", "status": "active", "current_period_end": 1_799_049_600,
        "items": {"data": [{"price": {"id": YEARLY_PRICE}}]}
    });

    assert_eq!(
        subscription_from(&answer).expect("readable").period_ends_at,
        Some(1_799_049_600)
    );
}

#[test]
fn a_subscription_set_to_cancel_on_a_date_counts_as_cancelling() {
    let answer = json!({
        "id": "sub_1", "customer": "cus_1", "status": "active", "cancel_at": 1_799_049_600,
        "items": {"data": []}
    });

    assert!(
        subscription_from(&answer)
            .expect("readable")
            .cancels_at_period_end
    );
}

#[test]
fn an_answer_without_an_id_is_refused() {
    assert!(subscription_from(&json!({"error": {"message": "No such subscription"}})).is_err());
}

#[test]
fn a_subscription_id_with_odd_characters_is_never_put_in_a_stripe_address() {
    assert!(subscription_address("sub_1/../customers").is_err());
    assert_eq!(
        subscription_address("sub_1AbC").as_deref(),
        Ok("https://api.stripe.com/v1/subscriptions/sub_1AbC")
    );
}
