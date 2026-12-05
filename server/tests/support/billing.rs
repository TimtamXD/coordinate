use std::sync::{Arc, Mutex};

use coordinate::app::router_for;
use coordinate::billing::model::{
    BillingSettings, CheckoutRequest, PortalRequest, StripeSubscription,
};
use coordinate::billing::signature::stripe_signature_for;
use coordinate::billing::stripe::{Billing, StripeFuture, StripeGateway};
use coordinate::coordinate::Coordinate;

use super::*;

pub const MONTHLY_PRICE: &str = "price_monthly_test";
pub const YEARLY_PRICE: &str = "price_yearly_test";
pub const WEBHOOK_SECRET: &str = "whsec_test_secret_for_coordinate";
pub const BILLING_SITE: &str = "https://coordinate.example";
pub const CHECKOUT_PAGE: &str = "https://checkout.stripe.com/c/pay/cs_test_1";
pub const PORTAL_PAGE: &str = "https://billing.stripe.com/p/session/test_1";
pub const STRIPE_WEBHOOK: &str = "/stripe/webhook";

pub fn billing_settings() -> BillingSettings {
    BillingSettings {
        secret_key: "sk_test_coordinate".into(),
        webhook_secret: WEBHOOK_SECRET.into(),
        monthly_price: MONTHLY_PRICE.into(),
        yearly_price: YEARLY_PRICE.into(),
        site_address: BILLING_SITE.into(),
    }
}

#[derive(Clone, Default)]
pub struct FakeStripe {
    checkouts: Arc<Mutex<Vec<CheckoutRequest>>>,
    portals: Arc<Mutex<Vec<PortalRequest>>>,
    subscriptions: Arc<Mutex<Vec<StripeSubscription>>>,
    is_down: Arc<Mutex<bool>>,
}

impl FakeStripe {
    pub fn goes_down(&self) {
        *self.is_down.lock().expect("stripe") = true;
    }

    pub fn has_subscription(&self, subscription: StripeSubscription) {
        let mut subscriptions = self.subscriptions.lock().expect("stripe");
        subscriptions.retain(|kept| kept.id != subscription.id);
        subscriptions.push(subscription);
    }

    pub fn checkouts(&self) -> Vec<CheckoutRequest> {
        self.checkouts.lock().expect("stripe").clone()
    }

    pub fn portals(&self) -> Vec<PortalRequest> {
        self.portals.lock().expect("stripe").clone()
    }

    fn answer<T: Send + 'static>(&self, value: T) -> StripeFuture<'_, T> {
        let is_down = *self.is_down.lock().expect("stripe");
        Box::pin(async move {
            if is_down {
                Err("Stripe is down".to_string())
            } else {
                Ok(value)
            }
        })
    }
}

impl StripeGateway for FakeStripe {
    fn start_checkout(&self, request: CheckoutRequest) -> StripeFuture<'_, String> {
        self.checkouts.lock().expect("stripe").push(request);
        self.answer(CHECKOUT_PAGE.to_string())
    }

    fn open_portal(&self, request: PortalRequest) -> StripeFuture<'_, String> {
        self.portals.lock().expect("stripe").push(request);
        self.answer(PORTAL_PAGE.to_string())
    }

    fn subscription(&self, subscription_id: &str) -> StripeFuture<'_, StripeSubscription> {
        let found = self
            .subscriptions
            .lock()
            .expect("stripe")
            .iter()
            .find(|subscription| subscription.id == subscription_id)
            .cloned();
        let is_down = *self.is_down.lock().expect("stripe");
        Box::pin(async move {
            match found {
                Some(subscription) if !is_down => Ok(subscription),
                _ => Err("no such subscription".to_string()),
            }
        })
    }
}

pub fn subscription(status: &str, price: &str, household_id: &str) -> StripeSubscription {
    StripeSubscription {
        id: "sub_1".into(),
        customer_id: "cus_1".into(),
        status: status.into(),
        price_id: Some(price.into()),
        period_ends_at: Some(unix("2027-01-04 08:00")),
        cancels_at_period_end: false,
        household_id: Some(household_id.into()),
    }
}

pub fn unix(text: &str) -> i64 {
    moment(text).and_utc().timestamp()
}

pub struct BillingHome {
    pub home: TestHome,
    pub stripe: FakeStripe,
    pub clock: MovableClock,
}

pub async fn app_with_billing(clock: &MovableClock, stripe: &FakeStripe) -> Router {
    let database = Database::in_memory().await.expect("in-memory database");
    app_with_billing_on(database, clock, stripe).await
}

pub async fn app_with_billing_on(
    database: Database,
    clock: &MovableClock,
    stripe: &FakeStripe,
) -> Router {
    let coordinate = Coordinate::start(database, clock.clone())
        .await
        .expect("Coordinate starts")
        .with_billing(Billing::new(billing_settings(), Arc::new(stripe.clone())));
    router_for(coordinate)
}

impl BillingHome {
    pub async fn set_up() -> BillingHome {
        BillingHome::set_up_at(SATURDAY_MORNING).await
    }

    pub async fn set_up_at(moment: &str) -> BillingHome {
        let clock = MovableClock::at(moment);
        let stripe = FakeStripe::default();
        let app = app_with_billing(&clock, &stripe).await;
        BillingHome {
            home: TestHome::set_up_on(app).await,
            stripe,
            clock,
        }
    }

    pub async fn days_pass(&mut self, days: i64) {
        self.clock.move_on(chrono::Duration::days(days));
        self.home.alex = Person::signs_in(&self.home.app, "Alex").await;
    }

    pub async fn plan(&self) -> Value {
        self.alex_sees("GET", "/api/billing", None).await.body
    }

    pub async fn alex_sees(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.home
            .alex
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    pub async fn alex_chooses(&self, plan: &str) -> Reply {
        self.alex_sees("POST", "/api/billing/checkout", Some(json!({"plan": plan})))
            .await
    }

    pub async fn sam_joins(&self) -> Person {
        let sam = Person::signs_up(&self.home.app, "Sam").await;
        sam.joins_with(&self.home.join_code).await;
        sam
    }

    pub async fn stripe_says(&self, event: Value) -> Reply {
        let payload = event.to_string();
        let signature = stripe_signature_for(payload.as_bytes(), WEBHOOK_SECRET, self.clock_unix());
        self.stripe_sends(&payload, &signature).await
    }

    pub async fn stripe_sends(&self, payload: &str, signature: &str) -> Reply {
        Visit::new(&self.home.app)
            .sent_by_another_site()
            .with_header("stripe-signature", signature)
            .post_text(STRIPE_WEBHOOK, payload)
            .await
    }

    pub fn clock_unix(&self) -> i64 {
        use coordinate::platform::clock::Clock;
        self.clock.now_utc().timestamp()
    }

    pub async fn alex_pays_for(&self, status: &str, price: &str) {
        self.stripe
            .has_subscription(subscription(status, price, &self.home.household_id));
        self.stripe_says(subscription_changed("sub_1")).await;
    }

    pub async fn add_a_chore_on_the_dashboard(&self) -> Reply {
        self.alex_sees(
            "POST",
            "/api/chores",
            Some(json!({"title": "Water the plants", "minutes": 10})),
        )
        .await
    }
}

pub fn checkout_finished(household_id: &str) -> Value {
    json!({
        "id": "evt_checkout",
        "type": "checkout.session.completed",
        "data": {"object": {
            "id": "cs_test_1",
            "client_reference_id": household_id,
            "customer": "cus_1",
            "subscription": "sub_1"
        }}
    })
}

pub fn subscription_changed(subscription_id: &str) -> Value {
    json!({
        "id": "evt_subscription",
        "type": "customer.subscription.updated",
        "data": {"object": {"id": subscription_id, "object": "subscription"}}
    })
}
