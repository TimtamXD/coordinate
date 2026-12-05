use serde::{Deserialize, Serialize};

pub const ACCESS_LASTS_SECONDS: i64 = 60 * 60;
pub const REFRESH_LASTS_DAYS: i64 = 30;
pub const SIGN_IN_CODE_LASTS_SECONDS: i64 = 60;
pub const UNNAMED_APP: &str = "An AI app";

#[derive(Debug, Deserialize)]
pub struct AppRegistration {
    pub client_name: Option<String>,
    #[serde(default)]
    pub redirect_uris: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct RegisteredApp {
    pub client_id: String,
    pub client_name: String,
    pub redirect_uris: Vec<String>,
    pub token_endpoint_auth_method: &'static str,
    pub grant_types: [&'static str; 2],
    pub response_types: [&'static str; 1],
}

#[derive(Debug, Deserialize)]
pub struct Approval {
    pub client_id: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub state: Option<String>,
    pub household_id: String,
}

#[derive(Debug, Serialize)]
pub struct Approved {
    pub redirect_to: String,
}

#[derive(Debug, Serialize)]
pub struct ConsentDetails {
    pub name: String,
    pub returns_to: String,
}

#[derive(Debug, Deserialize)]
pub struct TokenRequest {
    pub grant_type: String,
    pub code: Option<String>,
    pub code_verifier: Option<String>,
    pub client_id: Option<String>,
    pub redirect_uri: Option<String>,
    pub refresh_token: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Tokens {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct ConnectedApp {
    pub id: String,
    pub name: String,
    pub returns_to: String,
    pub connected_at: String,
    pub last_used_at: Option<String>,
}

pub struct StoredApp {
    pub id: String,
    pub name: String,
    pub return_addresses: Vec<String>,
}

pub struct SignInCode {
    pub client_id: String,
    pub member_id: String,
    pub return_address: String,
    pub challenge: String,
    pub expires_at: chrono::NaiveDateTime,
}

pub struct AppConnection {
    pub id: String,
    pub client_id: String,
    pub member_id: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum OAuthProblem {
    InvalidRedirect,
    InvalidClient,
    InvalidGrant,
    InvalidRequest,
    UnsupportedGrant,
    SlowDown,
}

impl OAuthProblem {
    pub fn code(&self) -> &'static str {
        match self {
            OAuthProblem::InvalidRedirect => "invalid_redirect_uri",
            OAuthProblem::InvalidClient => "invalid_client",
            OAuthProblem::InvalidGrant => "invalid_grant",
            OAuthProblem::InvalidRequest => "invalid_request",
            OAuthProblem::UnsupportedGrant => "unsupported_grant_type",
            OAuthProblem::SlowDown => "slow_down",
        }
    }
}
