use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::caller::Caller;
use super::errors::{ApiError, ApiResult};
use crate::coordinate::Coordinate;
use crate::households::management::require_dashboard;
use crate::households::model::{ClaimRequest, ServerStatus};
use crate::members::access::HouseholdAccess;
use crate::members::model::{Member, MemberProfile, NewAgentKey};

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/status", get(status))
        .route("/api/members", get(members))
        .route("/api/members/me", get(me))
        .route("/api/members/me/key", post(new_key))
        .route("/api/members/me/claim", post(claim))
        .route("/api/members/{member_id}", delete(remove))
        .route("/api/members/{member_id}/owner", post(make_owner))
}

async fn status(State(coordinate): State<Coordinate>, caller: Caller) -> ApiResult<ServerStatus> {
    Ok(Json(coordinate.status(caller.is_on_this_computer).await?))
}

async fn members(InHousehold(access): InHousehold) -> ApiResult<Vec<Member>> {
    Ok(Json(access.household.members().await?))
}

async fn me(InHousehold(HouseholdAccess { household, actor }): InHousehold) -> Json<MemberProfile> {
    Json(household.profile(&actor.member))
}

async fn new_key(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<NewAgentKey> {
    require_dashboard(&actor)?;
    Ok(Json(household.replace_key(&actor).await?))
}

async fn claim(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(claim): Json<ClaimRequest>,
) -> Result<StatusCode, ApiError> {
    household.claim_person(&actor, &claim.member_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(member_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.remove_member(&actor, &member_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn make_owner(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(member_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.make_owner(&actor, &member_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
