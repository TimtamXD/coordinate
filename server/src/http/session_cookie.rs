use axum::extract::FromRequestParts;
use axum::http::header::COOKIE;
use axum::http::request::Parts;

use super::errors::ApiError;
use crate::accounts::model::Account;
use crate::coordinate::Coordinate;
use crate::households::model::Hosting;
use crate::platform::errors::HouseholdError;

pub const SESSION_COOKIE: &str = "coordinate_session";
const SESSION_SECONDS: i64 = 30 * 24 * 60 * 60;

pub fn session_token(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == SESSION_COOKIE)
        .map(|(_, token)| token.to_string())
        .filter(|token| !token.is_empty())
}

fn secure_flag(coordinate: &Coordinate) -> &'static str {
    match coordinate.hosting() {
        Hosting::Cloud => "; Secure",
        Hosting::Home => "",
    }
}

pub fn session_cookie(coordinate: &Coordinate, token: &str) -> String {
    format!(
        "{SESSION_COOKIE}={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age={SESSION_SECONDS}{}",
        secure_flag(coordinate)
    )
}

pub fn ended_session_cookie(coordinate: &Coordinate) -> String {
    format!(
        "{SESSION_COOKIE}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{}",
        secure_flag(coordinate)
    )
}

pub struct SignedInAccount {
    pub account: Account,
    pub token: String,
}

impl FromRequestParts<Coordinate> for SignedInAccount {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        coordinate: &Coordinate,
    ) -> Result<SignedInAccount, ApiError> {
        let token = session_token(parts).ok_or(HouseholdError::Unauthorised)?;
        let account = coordinate.account_for_session(&token).await?;
        Ok(SignedInAccount { account, token })
    }
}
