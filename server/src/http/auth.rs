use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;

use super::errors::ApiError;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdError;

const BEARER_PREFIX: &str = "Bearer ";

pub struct SignedIn(pub Actor);

pub fn bearer_key(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix(BEARER_PREFIX))
        .map(|key| key.trim().to_string())
}

impl FromRequestParts<Household> for SignedIn {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        household: &Household,
    ) -> Result<SignedIn, ApiError> {
        let key = bearer_key(parts).ok_or(ApiError(HouseholdError::Unauthorised))?;
        Ok(SignedIn(household.actor_for_key(&key, None).await?))
    }
}
