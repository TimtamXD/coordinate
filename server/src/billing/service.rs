use chrono::{DateTime, NaiveDateTime};

use super::model::{
    BillingView, CheckoutRequest, Plan, PlanState, PlanView, PortalRequest, Price, StoredPlan,
    StripePage,
};
use super::rules::{checkout_trial_end, plan_state};
use super::store::{account_email, owner_names, plan_for};
use super::stripe::Billing;
use crate::coordinate::Coordinate;
use crate::households::management::require_owner;
use crate::members::model::{Actor, Role};
use crate::platform::errors::{HouseholdError, HouseholdResult};

const YEARLY_CENTS: u32 = 4900;
const MONTHLY_CENTS: u32 = 499;
const SHOWN_TIME_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";
const STRIPE_UNREACHABLE: &str =
    "Couldn't reach Stripe just now. Nothing was charged. Try again in a moment.";
const NOT_ON_THIS_COPY: &str = "Plan & billing";
const ALREADY_PAYING: &str =
    "This household already has a plan. Use Manage billing to switch or cancel it.";
const CHOOSE_A_PLAN_FIRST: &str = "Choose a plan first. Then Manage billing opens.";
const STILL_PAYING: &str = "This household still has a plan. Cancel it in Manage billing first, so nobody is charged for a household that's gone.";
const CHECKOUT_DONE: &str = "/billing?checkout=done";
const CHECKOUT_LEFT: &str = "/billing?checkout=left";
const BILLING_PAGE: &str = "/billing";

pub fn prices() -> Vec<Price> {
    vec![
        Price {
            plan: Plan::Yearly,
            cents: YEARLY_CENTS,
            every: "year",
        },
        Price {
            plan: Plan::Monthly,
            cents: MONTHLY_CENTS,
            every: "month",
        },
    ]
}

pub(super) fn shown_time(moment: NaiveDateTime) -> String {
    moment.format(SHOWN_TIME_FORMAT).to_string()
}

pub(super) fn from_unix(seconds: i64) -> Option<NaiveDateTime> {
    DateTime::from_timestamp(seconds, 0).map(|moment| moment.naive_utc())
}

fn joined_names(names: &[String]) -> String {
    match names {
        [] => "an owner".to_string(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} or {last}", first.join(", ")),
    }
}

fn look_only_message(stored: &StoredPlan, actor: &Actor, owners: &[String]) -> String {
    let what_ended = if stored.subscription_status.is_some() {
        "Your plan has ended"
    } else {
        "Your free trial has ended"
    };
    let next_step = if actor.member.role == Role::Owner {
        "Choose a plan in Plan & billing to keep changing things.".to_string()
    } else {
        format!(
            "Ask {} to choose a plan to keep changing things.",
            joined_names(owners)
        )
    };
    format!("{what_ended}. Everything is kept and you can still look. {next_step}")
}

impl Coordinate {
    fn billing_on(&self) -> HouseholdResult<&Billing> {
        self.billing
            .as_ref()
            .ok_or_else(|| HouseholdError::NotFound(NOT_ON_THIS_COPY.into()))
    }

    pub(crate) fn billing_now(&self) -> NaiveDateTime {
        self.clock.now_utc().naive_utc()
    }

    async fn stored_plan(&self, household_id: &str) -> HouseholdResult<StoredPlan> {
        plan_for(
            &*self.database.lock().await,
            household_id,
            self.billing_now(),
        )
        .await
    }

    pub async fn billing_view(
        &self,
        household_id: &str,
        actor: &Actor,
    ) -> HouseholdResult<BillingView> {
        if self.billing.is_none() {
            return Ok(BillingView {
                billing: "off",
                plan: None,
            });
        }
        let stored = self.stored_plan(household_id).await?;
        let state = plan_state(&stored, self.billing_now());
        let owners = owner_names(&*self.database.lock().await, household_id).await?;
        Ok(BillingView {
            billing: "on",
            plan: Some(PlanView {
                state: state.name(),
                plan: stored.plan.clone().filter(|_| state.is_paying()),
                had_trial: stored.had_trial,
                ever_paid: stored.subscription_status.is_some(),
                trial_ends_at: shown_time(stored.trial_ends_at),
                trial_days_left: state.trial_days_left(),
                paid_until: stored
                    .paid_until
                    .filter(|_| state.is_paying())
                    .map(shown_time),
                can_change_things: state.can_change_things(),
                can_manage: actor.member.role == Role::Owner,
                owners,
                prices: prices(),
            }),
        })
    }

    pub async fn require_changes_allowed(
        &self,
        household_id: &str,
        actor: &Actor,
    ) -> HouseholdResult<()> {
        if self.billing.is_none() {
            return Ok(());
        }
        let stored = self.stored_plan(household_id).await?;
        if plan_state(&stored, self.billing_now()).can_change_things() {
            return Ok(());
        }
        let owners = owner_names(&*self.database.lock().await, household_id).await?;
        Err(HouseholdError::ChooseAPlan(look_only_message(
            &stored, actor, &owners,
        )))
    }

    pub async fn is_paying(&self, household_id: &str) -> HouseholdResult<bool> {
        if self.billing.is_none() {
            return Ok(false);
        }
        let stored = self.stored_plan(household_id).await?;
        Ok(matches!(
            plan_state(&stored, self.billing_now()),
            PlanState::Paid | PlanState::PaymentFailed
        ))
    }

    pub async fn require_no_running_plan(&self, household_id: &str) -> HouseholdResult<()> {
        if self.is_paying(household_id).await? {
            return Err(HouseholdError::Conflict(STILL_PAYING.into()));
        }
        Ok(())
    }

    pub async fn start_checkout(
        &self,
        household_id: &str,
        actor: &Actor,
        plan: Plan,
    ) -> HouseholdResult<StripePage> {
        let billing = self.billing_on()?;
        require_owner(actor)?;
        let stored = self.stored_plan(household_id).await?;
        let now = self.billing_now();
        if plan_state(&stored, now).is_paying() {
            return Err(HouseholdError::Conflict(ALREADY_PAYING.into()));
        }
        let customer_email = match &actor.member.account_id {
            Some(account_id) => account_email(&*self.database.lock().await, account_id).await?,
            None => None,
        };
        let site = &billing.settings.site_address;
        let trial_ends_at = checkout_trial_end(stored.trial_ends_at, now);
        let request = CheckoutRequest {
            household_id: household_id.to_string(),
            price_id: billing.price_for(plan).to_string(),
            customer_id: stored.customer_id.clone(),
            customer_email,
            trial_ends_at,
            success_url: format!("{site}{CHECKOUT_DONE}"),
            cancel_url: format!("{site}{CHECKOUT_LEFT}"),
            idempotency_key: format!(
                "{household_id}-{plan:?}-{}-{}",
                now.format("%Y%m%d%H"),
                trial_ends_at.unwrap_or_default()
            ),
        };
        let url = billing
            .gateway
            .start_checkout(request)
            .await
            .map_err(stripe_unreachable)?;
        Ok(StripePage { url })
    }

    pub async fn manage_billing(
        &self,
        household_id: &str,
        actor: &Actor,
    ) -> HouseholdResult<StripePage> {
        let billing = self.billing_on()?;
        require_owner(actor)?;
        let stored = self.stored_plan(household_id).await?;
        let customer_id = stored
            .customer_id
            .ok_or_else(|| HouseholdError::Invalid(CHOOSE_A_PLAN_FIRST.into()))?;
        let request = PortalRequest {
            customer_id,
            return_url: format!("{}{BILLING_PAGE}", billing.settings.site_address),
        };
        let url = billing
            .gateway
            .open_portal(request)
            .await
            .map_err(stripe_unreachable)?;
        Ok(StripePage { url })
    }
}

pub(super) fn stripe_unreachable(problem: String) -> HouseholdError {
    eprintln!("stripe problem: {problem}");
    HouseholdError::Unavailable(STRIPE_UNREACHABLE.into())
}

impl Billing {
    pub fn price_for(&self, plan: Plan) -> &str {
        match plan {
            Plan::Monthly => &self.settings.monthly_price,
            Plan::Yearly => &self.settings.yearly_price,
        }
    }

    pub fn plan_for_price(&self, price_id: &str) -> Option<&'static str> {
        if price_id == self.settings.monthly_price {
            Some("monthly")
        } else if price_id == self.settings.yearly_price {
            Some("yearly")
        } else {
            None
        }
    }
}
