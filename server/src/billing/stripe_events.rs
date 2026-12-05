use serde::Deserialize;
use serde_json::Value;

use super::service::{from_unix, stripe_unreachable};
use super::signature::stripe_signature_is_valid;
use super::store::{SubscriptionUpdate, plan_for, remember_customer, remember_subscription};
use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult};

const CHECKOUT_FINISHED: &str = "checkout.session.completed";
const SUBSCRIPTION_EVENTS: &str = "customer.subscription.";
const NOT_FROM_STRIPE: &str = "That message isn't signed by Stripe";

#[derive(Debug, Deserialize)]
struct StripeEvent {
    #[serde(rename = "type")]
    kind: String,
    data: EventData,
}

#[derive(Debug, Deserialize)]
struct EventData {
    object: Value,
}

fn text_at(object: &Value, field: &str) -> Option<String> {
    object[field].as_str().map(str::to_string)
}

impl Coordinate {
    pub async fn hear_from_stripe(&self, payload: &[u8], signature: &str) -> HouseholdResult<()> {
        let Some(billing) = &self.billing else {
            return Err(HouseholdError::NotFound("That page".into()));
        };
        let now = self.clock.now_utc().timestamp();
        if !stripe_signature_is_valid(signature, payload, &billing.settings.webhook_secret, now) {
            return Err(HouseholdError::Invalid(NOT_FROM_STRIPE.into()));
        }
        let event: StripeEvent = serde_json::from_slice(payload)?;
        let object = &event.data.object;
        if event.kind == CHECKOUT_FINISHED {
            self.checkout_finished(object).await
        } else if event.kind.starts_with(SUBSCRIPTION_EVENTS) {
            match text_at(object, "id") {
                Some(subscription_id) => self.follow_subscription(&subscription_id).await,
                None => Ok(()),
            }
        } else {
            Ok(())
        }
    }

    async fn checkout_finished(&self, session: &Value) -> HouseholdResult<()> {
        let (Some(household_id), Some(customer_id), Some(subscription_id)) = (
            text_at(session, "client_reference_id"),
            text_at(session, "customer"),
            text_at(session, "subscription"),
        ) else {
            return Ok(());
        };
        if !self.household_exists(&household_id).await? {
            return Ok(());
        }
        remember_customer(
            &*self.database.lock().await,
            &household_id,
            &customer_id,
            &subscription_id,
        )
        .await?;
        self.follow_subscription(&subscription_id).await
    }

    async fn follow_subscription(&self, subscription_id: &str) -> HouseholdResult<()> {
        let Some(billing) = &self.billing else {
            return Ok(());
        };
        let subscription = billing
            .gateway
            .subscription(subscription_id)
            .await
            .map_err(stripe_unreachable)?;
        let Some(household_id) = subscription.household_id.clone() else {
            return Ok(());
        };
        if !self.household_exists(&household_id).await? {
            return Ok(());
        }
        let update = SubscriptionUpdate {
            plan: subscription
                .price_id
                .as_deref()
                .and_then(|price| billing.plan_for_price(price)),
            paid_until: subscription.period_ends_at.and_then(from_unix),
            subscription: &subscription,
            now: self.billing_now(),
        };
        remember_subscription(&*self.database.lock().await, &household_id, update).await
    }

    async fn household_exists(&self, household_id: &str) -> HouseholdResult<bool> {
        let connection = self.database.lock().await;
        match plan_for(&connection, household_id, self.billing_now()).await {
            Ok(_) => Ok(true),
            Err(HouseholdError::NotFound(_)) => Ok(false),
            Err(problem) => Err(problem),
        }
    }
}
