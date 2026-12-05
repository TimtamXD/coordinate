use axum::http::HeaderMap;
use axum::http::header::HOST;

pub const FORWARDED_SCHEME: &str = "x-forwarded-proto";
const SECURE: &str = "https";
const PLAIN: &str = "http";

pub fn public_origin(headers: &HeaderMap) -> String {
    let header = |name| headers.get(name).and_then(|value| value.to_str().ok());
    let scheme = match header(FORWARDED_SCHEME) {
        Some(SECURE) => SECURE,
        _ => PLAIN,
    };
    let host = header(HOST.as_str()).unwrap_or("localhost");
    format!("{scheme}://{host}")
}

pub const MCP_PATH: &str = "/mcp";

pub fn invite_path(token: &str) -> String {
    format!("/i/{token}")
}

pub fn resource_metadata_for(headers: &HeaderMap, resource_path: &str) -> String {
    format!(
        "{}/.well-known/oauth-protected-resource{resource_path}",
        public_origin(headers)
    )
}
