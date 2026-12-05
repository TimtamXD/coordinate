use std::sync::{Arc, Mutex};

use coordinate::notifications::push::{PushOutcome, PushTransport, PushTransportFuture};
use web_push_native::p256::SecretKey;
use web_push_native::{Auth, decrypt};

use super::*;

#[derive(Clone, Default)]
pub struct FakePushService {
    requests: Arc<Mutex<Vec<axum::http::Request<Vec<u8>>>>>,
    gone_endpoints: Arc<Mutex<Vec<String>>>,
}

impl FakePushService {
    pub fn says_gone(&self, browser: &Browser) {
        self.gone_endpoints
            .lock()
            .expect("gone list")
            .push(browser.endpoint.clone());
    }

    pub fn banners_for(&self, browser: &Browser) -> Vec<Value> {
        self.requests
            .lock()
            .expect("requests")
            .iter()
            .filter(|request| request.uri().to_string() == browser.endpoint)
            .map(|request| browser.reads(request.body()))
            .collect()
    }

    pub fn everything_sent(&self) -> usize {
        self.requests.lock().expect("requests").len()
    }

    pub fn first_request_headers(&self) -> axum::http::HeaderMap {
        self.requests.lock().expect("requests")[0].headers().clone()
    }
}

impl PushTransport for FakePushService {
    fn deliver(&self, request: axum::http::Request<Vec<u8>>) -> PushTransportFuture<'_> {
        let is_gone = self
            .gone_endpoints
            .lock()
            .expect("gone list")
            .contains(&request.uri().to_string());
        self.requests.lock().expect("requests").push(request);
        Box::pin(async move {
            if is_gone {
                PushOutcome::Gone
            } else {
                PushOutcome::Delivered
            }
        })
    }
}

pub struct Browser {
    pub endpoint: String,
    secret: SecretKey,
    auth: [u8; 16],
}

impl Browser {
    pub fn on(device: &str, seed: u8) -> Browser {
        Browser {
            endpoint: format!("https://fcm.googleapis.com/fcm/send/{device}"),
            secret: SecretKey::from_slice(&[seed; 32]).expect("browser key"),
            auth: [seed; 16],
        }
    }

    pub fn subscription(&self, time_zone: &str) -> Value {
        use base64ct::{Base64UrlUnpadded, Encoding};
        let public_key = self.secret.public_key().to_sec1_bytes();
        json!({
            "endpoint": self.endpoint,
            "keys": {
                "p256dh": Base64UrlUnpadded::encode_string(&public_key),
                "auth": Base64UrlUnpadded::encode_string(&self.auth),
            },
            "time_zone": time_zone,
        })
    }

    fn reads(&self, body: &[u8]) -> Value {
        let auth = Auth::clone_from_slice(&self.auth);
        let plain = decrypt(body.to_vec(), &self.secret, &auth).expect("banner decrypts");
        serde_json::from_slice(&plain).expect("banner is JSON")
    }
}

pub struct PingHome {
    pub home: TestHome,
    pub push: FakePushService,
    pub clock: MovableClock,
    pub sam: Person,
    pub sam_id: String,
    pub sam_key: String,
    pub sams_phone: Browser,
    pub alexs_laptop: Browser,
}

impl PingHome {
    pub async fn set_up() -> PingHome {
        PingHome::set_up_at(SATURDAY_MORNING).await
    }

    pub async fn set_up_at(now: &str) -> PingHome {
        let clock = MovableClock::at(now);
        let push = FakePushService::default();
        let database = Database::in_memory().await.expect("in-memory database");
        let app = coordinate::app::build_app_with_push(
            database,
            clock.clone(),
            std::sync::Arc::new(push.clone()),
        )
        .await;
        let home = TestHome::set_up_on(app).await;
        let sam = home.sam_joins().await;
        let sam_id = sam.member_id_in(&home.household_id).await;
        let sam_key = sam.new_agent_key(&home.household_id).await;
        PingHome {
            home,
            push,
            clock,
            sam,
            sam_id,
            sam_key,
            sams_phone: Browser::on("sams-phone", 7),
            alexs_laptop: Browser::on("alexs-laptop", 9),
        }
    }

    pub async fn sam_turns_on_banners(&self) -> Reply {
        self.sam_turns_on_banners_in("UTC").await
    }

    pub async fn sam_turns_on_banners_in(&self, time_zone: &str) -> Reply {
        self.as_sam(
            "POST",
            "/api/notifications/devices",
            Some(self.sams_phone.subscription(time_zone)),
        )
        .await
    }

    pub async fn as_sam(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.sam
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    pub async fn as_alex(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.home
            .alex
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    pub async fn alex_pings_sam(&self, message: &str) -> Reply {
        self.as_alex(
            "POST",
            "/api/pings",
            Some(json!({"to": self.sam_id, "message": message})),
        )
        .await
    }

    pub async fn alex_reminds_sam(&self, message: &str, at: &str) -> Reply {
        self.as_alex(
            "POST",
            "/api/reminders",
            Some(json!({"for": self.sam_id, "message": message, "at": at})),
        )
        .await
    }

    pub async fn sam_changes_settings(&self, changes: Value) -> Reply {
        self.as_sam("PUT", "/api/notifications/settings", Some(changes))
            .await
    }

    pub fn clock_reaches(&self, text: &str) {
        let target = moment(text);
        let now = coordinate::platform::clock::Clock::now(&self.clock);
        self.clock.move_on(target - now);
    }

    pub async fn time_passes_to(&self, text: &str) {
        self.clock_reaches(text);
        let reply = Visit::new(&self.home.app)
            .send("GET", "/api/reminders/send-due", None)
            .await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text);
    }

    pub fn sams_banners(&self) -> Vec<Value> {
        self.push.banners_for(&self.sams_phone)
    }

    pub fn sams_banner_texts(&self) -> Vec<String> {
        self.sams_banners()
            .iter()
            .map(|banner| {
                format!(
                    "{}: {}",
                    text_at(banner, &["title"]),
                    text_at(banner, &["body"])
                )
            })
            .collect()
    }

    pub async fn alex_agent_uses(&self, tool: &str, arguments: Value) -> ToolAnswer {
        self.home.alex_agent_uses(tool, arguments).await
    }

    pub async fn sam_agent_uses(&self, tool: &str, arguments: Value) -> ToolAnswer {
        agent_uses(&self.home.app, &self.sam_key, tool, arguments).await
    }
}
