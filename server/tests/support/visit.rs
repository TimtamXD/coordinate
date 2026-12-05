use super::*;

pub struct Reply {
    pub status: StatusCode,
    pub body: Value,
    pub text: String,
    pub session: Option<String>,
    pub set_cookie: Option<String>,
    pub www_authenticate: Option<String>,
    pub cache_control: Option<String>,
    pub referrer_policy: Option<String>,
    pub content_type: Option<String>,
    pub content_disposition: Option<String>,
}

pub struct Visit {
    app: Router,
    session: Option<String>,
    household_id: Option<String>,
    key: Option<String>,
    address: Option<String>,
    is_from_dashboard: bool,
    headers: Vec<(String, String)>,
}

impl Visit {
    pub fn new(app: &Router) -> Visit {
        Visit {
            app: app.clone(),
            session: None,
            household_id: None,
            key: None,
            address: Some(HOME_ADDRESS.into()),
            is_from_dashboard: true,
            headers: Vec::new(),
        }
    }

    pub fn from(mut self, address: &str) -> Visit {
        self.address = Some(address.to_string());
        self
    }

    pub fn with_session(mut self, session: &str) -> Visit {
        self.session = Some(session.to_string());
        self
    }

    pub fn in_household(mut self, household_id: &str) -> Visit {
        self.household_id = Some(household_id.to_string());
        self
    }

    pub fn with_key(mut self, key: &str) -> Visit {
        self.key = Some(key.to_string());
        self
    }

    pub fn sent_by_another_site(mut self) -> Visit {
        self.is_from_dashboard = false;
        self
    }

    pub fn with_header(mut self, name: &str, value: &str) -> Visit {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub async fn send(self, method: &str, path: &str, body: Option<Value>) -> Reply {
        let text = body.map(|value| value.to_string()).unwrap_or_default();
        self.send_text(method, path, "application/json", text).await
    }

    pub async fn send_form(self, path: &str, form: &str) -> Reply {
        self.send_text(
            "POST",
            path,
            "application/x-www-form-urlencoded",
            form.to_string(),
        )
        .await
    }

    pub async fn post_text(self, path: &str, text: &str) -> Reply {
        self.send_text("POST", path, "application/json", text.to_string())
            .await
    }

    pub async fn send_file(self, path: &str, text: String) -> Reply {
        self.send_text("POST", path, "application/json", text).await
    }

    async fn send_text(self, method: &str, path: &str, content_type: &str, text: String) -> Reply {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", content_type);
        if self.is_from_dashboard {
            request = request.header(DASHBOARD_HEADER, "dashboard");
        }
        if let Some(session) = &self.session {
            request = request.header("cookie", format!("coordinate_session={session}"));
        }
        if let Some(household_id) = &self.household_id {
            request = request.header(HOUSEHOLD_HEADER, household_id);
        }
        if let Some(key) = &self.key {
            request = request.header("authorization", format!("Bearer {key}"));
        }
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        let mut request = request.body(Body::from(text)).expect("request");
        if let Some(address) = &self.address {
            let socket: SocketAddr = format!("{address}:50000").parse().expect("address");
            request.extensions_mut().insert(ConnectInfo(socket));
        }
        reply_from(self.app.oneshot(request).await.expect("response")).await
    }
}

fn header_text(headers: &axum::http::HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

async fn reply_from(response: axum::response::Response) -> Reply {
    let status = response.status();
    let headers = response.headers();
    let cache_control = header_text(headers, "cache-control");
    let referrer_policy = header_text(headers, "referrer-policy");
    let content_type = header_text(headers, "content-type");
    let content_disposition = header_text(headers, "content-disposition");
    let www_authenticate = header_text(headers, "www-authenticate");
    let set_cookie = header_text(headers, "set-cookie");
    let session = set_cookie.as_deref().and_then(session_from_cookie);
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let text = String::from_utf8_lossy(&bytes).to_string();
    let body = serde_json::from_str(&text).unwrap_or(Value::Null);
    Reply {
        status,
        body,
        text,
        session,
        set_cookie,
        www_authenticate,
        cache_control,
        referrer_policy,
        content_type,
        content_disposition,
    }
}

fn session_from_cookie(cookie: &str) -> Option<String> {
    cookie
        .split(';')
        .next()?
        .strip_prefix("coordinate_session=")
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}
