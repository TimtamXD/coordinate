#![allow(dead_code)]

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::NaiveDateTime;
use coordinate::app::build_app;
use coordinate::platform::clock::FixedClock;
use coordinate::platform::database::Database;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

pub const SATURDAY_MORNING: &str = "2026-12-05 08:00";

pub struct Reply {
    pub status: StatusCode,
    pub body: Value,
    pub text: String,
}

pub struct TestHome {
    pub app: Router,
    pub alex_key: String,
    pub alex_id: String,
}

impl TestHome {
    pub async fn set_up() -> TestHome {
        let app = fresh_app().await;
        let reply = send(
            &app,
            "POST",
            "/api/setup",
            None,
            Some(json!({"home_name": "Our place", "your_name": "Alex"})),
        )
        .await;
        TestHome {
            app,
            alex_key: reply.body["key"].as_str().expect("setup key").to_string(),
            alex_id: reply.body["member"]["id"]
                .as_str()
                .expect("member id")
                .to_string(),
        }
    }

    pub async fn as_alex(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        send(&self.app, method, path, Some(&self.alex_key), body).await
    }

    pub async fn with_key(
        &self,
        key: &str,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Reply {
        send(&self.app, method, path, Some(key), body).await
    }

    pub async fn anonymous(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        send(&self.app, method, path, None, body).await
    }

    pub async fn invite_sam(&self) -> (String, String) {
        let reply = self
            .as_alex("POST", "/api/members", Some(json!({"name": "Sam"})))
            .await;
        (
            reply.body["member"]["id"]
                .as_str()
                .expect("sam id")
                .to_string(),
            reply.body["key"].as_str().expect("sam key").to_string(),
        )
    }
}

pub async fn fresh_app() -> Router {
    let database = Database::in_memory().await.expect("in-memory database");
    let clock = FixedClock::at(moment(SATURDAY_MORNING));
    build_app(database, clock)
}

pub fn moment(text: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").expect("test time")
}

pub async fn send(
    app: &Router,
    method: &str,
    path: &str,
    key: Option<&str>,
    body: Option<Value>,
) -> Reply {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    if let Some(key) = key {
        request = request.header("authorization", format!("Bearer {key}"));
    }
    let payload = body.map(|value| value.to_string()).unwrap_or_default();
    let response = app
        .clone()
        .oneshot(request.body(Body::from(payload)).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let text = String::from_utf8_lossy(&bytes).to_string();
    let body = serde_json::from_str(&text).unwrap_or(Value::Null);
    Reply { status, body, text }
}

pub fn rpc(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
}

pub fn call(tool: &str, arguments: Value) -> Value {
    rpc("tools/call", json!({"name": tool, "arguments": arguments}))
}

pub fn tool_text(reply: &Value) -> String {
    reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}
