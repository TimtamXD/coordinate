use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Plan {
    Monthly,
    Yearly,
}

#[derive(Clone, PartialEq, Eq)]
pub struct BillingSettings {
    pub secret_key: String,
    pub webhook_secret: String,
    pub monthly_price: String,
    pub yearly_price: String,
    pub site_address: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutRequest {
    pub household_id: String,
    pub price_id: String,
    pub customer_id: Option<String>,
    pub customer_email: Option<String>,
    pub trial_ends_at: Option<i64>,
    pub success_url: String,
    pub cancel_url: String,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortalRequest {
    pub customer_id: String,
    pub return_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripeSubscription {
    pub id: String,
    pub customer_id: String,
    pub status: String,
    pub price_id: Option<String>,
    pub period_ends_at: Option<i64>,
    pub cancels_at_period_end: bool,
    pub household_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StoredPlan {
    pub trial_ends_at: NaiveDateTime,
    pub had_trial: bool,
    pub customer_id: Option<String>,
    pub subscription_id: Option<String>,
    pub subscription_status: Option<String>,
    pub plan: Option<String>,
    pub paid_until: Option<NaiveDateTime>,
    pub cancels_at_period_end: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanState {
    Trial { days_left: i64 },
    Paid,
    PaymentFailed,
    Cancelling,
    Ended,
}

#[derive(Debug, Clone, Serialize)]
pub struct Price {
    pub plan: Plan,
    pub cents: u32,
    pub every: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct BillingView {
    pub billing: &'static str,
    #[serde(flatten)]
    pub plan: Option<PlanView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanView {
    pub state: &'static str,
    pub plan: Option<String>,
    pub had_trial: bool,
    pub ever_paid: bool,
    pub trial_ends_at: String,
    pub trial_days_left: Option<i64>,
    pub paid_until: Option<String>,
    pub can_change_things: bool,
    pub can_manage: bool,
    pub owners: Vec<String>,
    pub prices: Vec<Price>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlanChoice {
    pub plan: Plan,
}

#[derive(Debug, Clone, Serialize)]
pub struct StripePage {
    pub url: String,
}
