use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;

use super::errors::ApiError;
use super::session_cookie::{SignedInAccount, session_token};
use crate::coordinate::Coordinate;
use crate::event_log::model::{RequestAttribution, WhoAsked};
use crate::members::access::HouseholdAccess;
use crate::platform::errors::HouseholdError;

const BEARER_PREFIX: &str = "Bearer ";
pub const HOUSEHOLD_HEADER: &str = "x-coordinate-household";

pub struct InHousehold(pub HouseholdAccess);

pub fn bearer_key(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix(BEARER_PREFIX))
        .map(|key| key.trim().to_string())
}

fn chosen_household(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get(HOUSEHOLD_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

pub fn attribute_request(parts: &Parts, access: &HouseholdAccess) {
    if let Some(attribution) = parts.extensions.get::<RequestAttribution>() {
        attribution.record(WhoAsked::acting_in(access.household.id(), &access.actor));
    }
}

impl FromRequestParts<Coordinate> for InHousehold {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        coordinate: &Coordinate,
    ) -> Result<InHousehold, ApiError> {
        let access = household_access(parts, coordinate).await?;
        attribute_request(parts, &access);
        Ok(InHousehold(access))
    }
}

async fn household_access(
    parts: &mut Parts,
    coordinate: &Coordinate,
) -> Result<HouseholdAccess, ApiError> {
    if let Some(key) = bearer_key(parts) {
        return Ok(coordinate.agent_access(&key).await?);
    }
    if session_token(parts).is_none() {
        return Err(HouseholdError::Unauthorised.into());
    }
    let SignedInAccount { account, .. } =
        SignedInAccount::from_request_parts(parts, coordinate).await?;
    let household_id = chosen_household(parts)
        .ok_or_else(|| HouseholdError::Invalid("Choose a household first".into()))?;
    Ok(coordinate.dashboard_access(&account, &household_id).await?)
}
