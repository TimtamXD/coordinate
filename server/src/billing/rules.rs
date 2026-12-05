use chrono::{Duration, NaiveDateTime};

use super::model::{PlanState, StoredPlan};

pub const TRIAL_DAYS: i64 = 30;
const SHORTEST_STRIPE_TRIAL_HOURS: i64 = 48;
const SECONDS_IN_A_DAY: i64 = 24 * 60 * 60;
const STILL_PAYING: [&str; 2] = ["active", "trialing"];
const PAYMENT_FAILED: &str = "past_due";

pub fn trial_end_for(trial_starts_at: NaiveDateTime) -> NaiveDateTime {
    trial_starts_at + Duration::days(TRIAL_DAYS)
}

pub fn plan_state(stored: &StoredPlan, now: NaiveDateTime) -> PlanState {
    match stored.subscription_status.as_deref() {
        Some(status) if STILL_PAYING.contains(&status) && stored.cancels_at_period_end => {
            PlanState::Cancelling
        }
        Some(status) if STILL_PAYING.contains(&status) => PlanState::Paid,
        Some(PAYMENT_FAILED) => PlanState::PaymentFailed,
        _ => own_trial_state(stored.trial_ends_at, now),
    }
}

fn own_trial_state(trial_ends_at: NaiveDateTime, now: NaiveDateTime) -> PlanState {
    let seconds_left = (trial_ends_at - now).num_seconds();
    if seconds_left <= 0 {
        return PlanState::Ended;
    }
    PlanState::Trial {
        days_left: (seconds_left + SECONDS_IN_A_DAY - 1) / SECONDS_IN_A_DAY,
    }
}

pub fn checkout_trial_end(trial_ends_at: NaiveDateTime, now: NaiveDateTime) -> Option<i64> {
    let is_long_enough_for_stripe =
        trial_ends_at - now >= Duration::hours(SHORTEST_STRIPE_TRIAL_HOURS);
    is_long_enough_for_stripe.then(|| trial_ends_at.and_utc().timestamp())
}

impl PlanState {
    pub fn can_change_things(&self) -> bool {
        !matches!(self, PlanState::Ended)
    }

    pub fn is_paying(&self) -> bool {
        matches!(
            self,
            PlanState::Paid | PlanState::PaymentFailed | PlanState::Cancelling
        )
    }

    pub fn name(&self) -> &'static str {
        match self {
            PlanState::Trial { .. } => "trial",
            PlanState::Paid => "paid",
            PlanState::PaymentFailed => "payment_failed",
            PlanState::Cancelling => "cancelling",
            PlanState::Ended => "ended",
        }
    }

    pub fn trial_days_left(&self) -> Option<i64> {
        match self {
            PlanState::Trial { days_left } => Some(*days_left),
            _ => None,
        }
    }
}
