use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use base64ct::{Base64UrlUnpadded, Encoding};
use web_push_native::p256::PublicKey;
use web_push_native::{Auth, WebPushBuilder};

use super::model::{Notice, PushDevice};
use super::vapid::PushKeys;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};

const PROJECT_CONTACT: &str = "https://github.com/timmytamz/coordinate";
const BANNER_KEPT_FOR: Duration = Duration::from_secs(12 * 60 * 60);
const AUTH_BYTES: usize = 16;
const WAIT_FOR_PUSH_SERVICE: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushOutcome {
    Delivered,
    Gone,
    Failed,
}

pub type PushTransportFuture<'transport> =
    Pin<Box<dyn Future<Output = PushOutcome> + Send + 'transport>>;

pub trait PushTransport: Send + Sync {
    fn deliver(&self, request: http::Request<Vec<u8>>) -> PushTransportFuture<'_>;
}

#[derive(Clone)]
pub struct Push {
    pub transport: Arc<dyn PushTransport>,
    pub keys: Arc<PushKeys>,
}

pub fn checked_device_keys(p256dh: &str, auth: &str) -> HouseholdResult<()> {
    device_keys(p256dh, auth).map(|_| ())
}

fn device_keys(p256dh: &str, auth: &str) -> HouseholdResult<(PublicKey, Auth)> {
    let public_key = Base64UrlUnpadded::decode_vec(p256dh.trim_end_matches('='))
        .ok()
        .and_then(|bytes| PublicKey::from_sec1_bytes(&bytes).ok());
    let auth = Base64UrlUnpadded::decode_vec(auth.trim_end_matches('='))
        .ok()
        .filter(|bytes| bytes.len() == AUTH_BYTES);
    match (public_key, auth) {
        (Some(public_key), Some(auth)) => Ok((public_key, Auth::clone_from_slice(&auth))),
        _ => invalid("This browser sent keys Coordinate can't use. Try turning banners on again."),
    }
}

impl Push {
    pub async fn send(&self, device: &PushDevice, notice: &Notice) -> HouseholdResult<PushOutcome> {
        let (public_key, auth) = device_keys(&device.p256dh, &device.auth)?;
        let endpoint = device
            .endpoint
            .parse()
            .map_err(|_| HouseholdError::Corrupt("a stored push address".into()))?;
        let request = WebPushBuilder::new(endpoint, public_key, auth)
            .with_valid_duration(BANNER_KEPT_FOR)
            .with_vapid(&self.keys.key_pair, PROJECT_CONTACT)
            .build(serde_json::to_vec(notice)?)
            .map_err(|problem| HouseholdError::Corrupt(format!("push encryption: {problem}")))?;
        Ok(self.transport.deliver(request).await)
    }
}

pub struct WebPushTransport {
    client: reqwest::Client,
}

impl Default for WebPushTransport {
    fn default() -> WebPushTransport {
        WebPushTransport {
            client: reqwest::Client::builder()
                .timeout(WAIT_FOR_PUSH_SERVICE)
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("an HTTP client with fixed settings builds"),
        }
    }
}

impl PushTransport for WebPushTransport {
    fn deliver(&self, request: http::Request<Vec<u8>>) -> PushTransportFuture<'_> {
        Box::pin(async move {
            let Ok(request) = reqwest::Request::try_from(request) else {
                return PushOutcome::Failed;
            };
            match self.client.execute(request).await {
                Ok(response) if response.status().is_success() => PushOutcome::Delivered,
                Ok(response) if [404, 410].contains(&response.status().as_u16()) => {
                    PushOutcome::Gone
                }
                _ => PushOutcome::Failed,
            }
        })
    }
}
