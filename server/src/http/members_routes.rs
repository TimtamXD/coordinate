use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};

use crate::platform::errors::HouseholdError;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::SignedIn;
use super::errors::{ApiError, ApiResult};
use crate::household::Household;
use crate::members::model::{HomeSetup, HomeStatus, Invitation, Member, MemberProfile, NewMember};

pub fn routes() -> Router<Household> {
    Router::new()
        .route("/api/status", get(status))
        .route("/api/setup", post(set_up))
        .route("/api/members", get(members).post(invite))
        .route("/api/members/me", get(me))
        .route("/api/members/me/key", post(new_key))
}

async fn status(State(household): State<Household>) -> ApiResult<HomeStatus> {
    Ok(Json(household.home_status().await?))
}

const FORWARDED_HEADERS: [&str; 2] = ["cf-connecting-ip", "x-forwarded-for"];

async fn set_up(
    State(household): State<Household>,
    headers: HeaderMap,
    Json(setup): Json<HomeSetup>,
) -> Result<(StatusCode, Json<Invitation>), ApiError> {
    if FORWARDED_HEADERS
        .iter()
        .any(|name| headers.contains_key(*name))
    {
        return Err(HouseholdError::Forbidden(
            "Set up your home on the computer running Coordinate".into(),
        )
        .into());
    }
    Ok((
        StatusCode::CREATED,
        Json(household.set_up_home(setup).await?),
    ))
}

async fn members(
    State(household): State<Household>,
    _signed_in: SignedIn,
) -> ApiResult<Vec<Member>> {
    Ok(Json(household.members().await?))
}

async fn invite(
    State(household): State<Household>,
    _signed_in: SignedIn,
    Json(new_member): Json<NewMember>,
) -> Result<(StatusCode, Json<Invitation>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.invite(new_member).await?),
    ))
}

async fn me(State(household): State<Household>, SignedIn(actor): SignedIn) -> Json<MemberProfile> {
    Json(household.profile(&actor.member))
}

async fn new_key(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
) -> ApiResult<Invitation> {
    Ok(Json(household.replace_key(&actor.member).await?))
}
