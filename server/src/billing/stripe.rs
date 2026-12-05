use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use super::model::{BillingSettings, CheckoutRequest, PortalRequest, StripeSubscription};

pub type StripeFuture<'call, T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'call>>;

pub trait StripeGateway: Send + Sync {
    fn start_checkout(&self, request: CheckoutRequest) -> StripeFuture<'_, String>;
    fn open_portal(&self, request: PortalRequest) -> StripeFuture<'_, String>;
    fn subscription(&self, subscription_id: &str) -> StripeFuture<'_, StripeSubscription>;
}

#[derive(Clone)]
pub struct Billing {
    pub settings: Arc<BillingSettings>,
    pub gateway: Arc<dyn StripeGateway>,
}

impl Billing {
    pub fn new(settings: BillingSettings, gateway: Arc<dyn StripeGateway>) -> Billing {
        Billing {
            settings: Arc::new(settings),
            gateway,
        }
    }
}
