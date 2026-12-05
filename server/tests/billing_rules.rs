mod support;

use coordinate::billing::model::{BillingSettings, PlanState, StoredPlan};
use coordinate::billing::rules::{checkout_trial_end, plan_state};
use coordinate::billing::signature::{stripe_signature_for, stripe_signature_is_valid};
use support::*;

const SECRET: &str = "whsec_coordinate_rules";
const PAYLOAD: &[u8] = br#"{"id":"evt_1"}"#;

fn sent_at() -> i64 {
    unix("2026-12-05 08:00")
}

fn trial_until(text: &str) -> StoredPlan {
    StoredPlan {
        trial_ends_at: moment(text),
        ..StoredPlan::default()
    }
}

fn paid(status: &str, until: &str) -> StoredPlan {
    StoredPlan {
        trial_ends_at: moment("2027-01-04 08:00"),
        subscription_status: Some(status.into()),
        plan: Some("yearly".into()),
        paid_until: Some(moment(until)),
        ..StoredPlan::default()
    }
}

fn settings_from(pairs: &[(&str, &str)]) -> Result<Option<BillingSettings>, String> {
    let pairs: Vec<(String, String)> = pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    BillingSettings::from_lookup(|name| {
        pairs
            .iter()
            .find(|(wanted, _)| wanted == name)
            .map(|(_, value)| value.clone())
    })
}

const ALL_STRIPE_SETTINGS: [(&str, &str); 5] = [
    ("STRIPE_SECRET_KEY", "rk_live_abc"),
    ("STRIPE_WEBHOOK_SECRET", "whsec_abc"),
    ("STRIPE_MONTHLY_PRICE", "price_month"),
    ("STRIPE_YEARLY_PRICE", "price_year"),
    ("COORDINATE_SITE_ADDRESS", "https://coordinate.app"),
];

#[test]
fn a_message_signed_with_the_webhook_secret_is_trusted() {
    let signature = stripe_signature_for(PAYLOAD, SECRET, sent_at());

    assert!(stripe_signature_is_valid(
        &signature,
        PAYLOAD,
        SECRET,
        sent_at() + 60
    ));
}

#[test]
fn a_message_signed_with_another_secret_is_refused() {
    let signature = stripe_signature_for(PAYLOAD, "whsec_someone_else", sent_at());

    assert!(!stripe_signature_is_valid(
        &signature,
        PAYLOAD,
        SECRET,
        sent_at()
    ));
}

#[test]
fn a_message_changed_after_signing_is_refused() {
    let signature = stripe_signature_for(PAYLOAD, SECRET, sent_at());

    assert!(!stripe_signature_is_valid(
        &signature,
        br#"{"id":"evt_2"}"#,
        SECRET,
        sent_at()
    ));
}

#[test]
fn a_signed_message_replayed_six_minutes_later_is_refused() {
    let signature = stripe_signature_for(PAYLOAD, SECRET, sent_at());

    assert!(!stripe_signature_is_valid(
        &signature,
        PAYLOAD,
        SECRET,
        sent_at() + 6 * 60
    ));
}

#[test]
fn a_rolled_secret_still_works_when_any_of_the_signatures_match() {
    let good = stripe_signature_for(PAYLOAD, SECRET, sent_at());
    let header = format!("{good},v1=00ff00ff");

    assert!(stripe_signature_is_valid(
        &header,
        PAYLOAD,
        SECRET,
        sent_at()
    ));
}

#[test]
fn a_garbled_signature_header_is_refused() {
    assert!(!stripe_signature_is_valid(
        "nonsense",
        PAYLOAD,
        SECRET,
        sent_at()
    ));
    assert!(!stripe_signature_is_valid("", PAYLOAD, SECRET, sent_at()));
}

#[test]
fn twenty_three_days_into_a_trial_leaves_seven_days() {
    let state = plan_state(&trial_until("2027-01-04 08:00"), moment("2026-12-28 08:00"));

    assert_eq!(state, PlanState::Trial { days_left: 7 });
}

#[test]
fn the_last_hours_of_a_trial_count_as_one_day_left() {
    let state = plan_state(&trial_until("2027-01-04 08:00"), moment("2027-01-04 02:00"));

    assert_eq!(state, PlanState::Trial { days_left: 1 });
}

#[test]
fn a_trial_that_has_run_out_with_no_plan_has_ended() {
    let state = plan_state(&trial_until("2027-01-04 08:00"), moment("2027-01-04 08:00"));

    assert_eq!(state, PlanState::Ended);
    assert!(!state.can_change_things());
}

#[test]
fn a_paid_plan_during_the_trial_counts_as_paid() {
    let state = plan_state(
        &paid("trialing", "2027-01-04 08:00"),
        moment("2026-12-12 08:00"),
    );

    assert_eq!(state, PlanState::Paid);
}

#[test]
fn a_declined_card_keeps_everything_working_while_stripe_retries() {
    let state = plan_state(
        &paid("past_due", "2027-01-04 08:00"),
        moment("2027-01-05 08:00"),
    );

    assert_eq!(state, PlanState::PaymentFailed);
    assert!(state.can_change_things());
}

#[test]
fn a_cancelled_plan_works_until_the_paid_time_runs_out() {
    let mut cancelling = paid("active", "2027-02-04 08:00");
    cancelling.cancels_at_period_end = true;

    assert_eq!(
        plan_state(&cancelling, moment("2027-01-20 08:00")),
        PlanState::Cancelling
    );
}

#[test]
fn a_plan_stripe_has_ended_is_look_only() {
    let state = plan_state(
        &paid("canceled", "2027-02-04 08:00"),
        moment("2027-02-05 08:00"),
    );

    assert_eq!(state, PlanState::Ended);
}

#[test]
fn an_unfinished_first_payment_still_leaves_the_trial_running() {
    let state = plan_state(
        &paid("incomplete", "2027-01-04 08:00"),
        moment("2026-12-12 08:00"),
    );

    assert_eq!(state, PlanState::Trial { days_left: 23 });
}

#[test]
fn checkout_keeps_the_households_own_trial_end() {
    let trial_end = checkout_trial_end(moment("2027-01-04 08:00"), moment("2026-12-12 08:00"));

    assert_eq!(trial_end, Some(unix("2027-01-04 08:00")));
}

#[test]
fn checkout_with_under_two_days_of_trial_left_charges_today() {
    let trial_end = checkout_trial_end(moment("2027-01-04 08:00"), moment("2027-01-02 09:00"));

    assert_eq!(trial_end, None);
}

#[test]
fn billing_stays_off_when_no_stripe_settings_are_given() {
    assert_eq!(settings_from(&[]), Ok(None));
}

#[test]
fn billing_turns_on_when_every_stripe_setting_is_given() {
    let settings = settings_from(&ALL_STRIPE_SETTINGS)
        .expect("valid")
        .expect("on");

    assert_eq!(settings.site_address, "https://coordinate.app");
}

#[test]
fn half_the_stripe_settings_is_refused_rather_than_running_free_by_mistake() {
    let refusal = settings_from(&ALL_STRIPE_SETTINGS[..2]).expect_err("refused");

    assert!(refusal.contains("STRIPE_MONTHLY_PRICE"), "{refusal}");
}

#[test]
fn a_publishable_key_in_place_of_the_secret_key_is_refused() {
    let mut pairs = ALL_STRIPE_SETTINGS;
    pairs[0] = ("STRIPE_SECRET_KEY", "pk_live_abc");

    assert!(settings_from(&pairs).is_err());
}

#[test]
fn a_site_address_without_https_is_refused() {
    let mut pairs = ALL_STRIPE_SETTINGS;
    pairs[4] = ("COORDINATE_SITE_ADDRESS", "http://coordinate.app");

    assert!(settings_from(&pairs).is_err());
}
