use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};

use super::auth::InHousehold;
use super::caller::Caller;
use super::errors::{ApiError, ApiResult};
use super::session_cookie::SignedInAccount;
use crate::coordinate::Coordinate;
use crate::households::management::require_owner;
use crate::households::model::{
    ClaimRequest, HouseholdNaming, JoinRequest, JoinedHousehold, NewJoinCode, StartedHousehold,
};
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/households", post(start))
        .route("/api/households/join", post(join))
        .route("/api/households/claim-from-before", post(claim_from_before))
        .route(
            "/api/household",
            axum::routing::patch(rename).delete(delete),
        )
        .route("/api/household/join-code", post(new_join_code))
        .route("/api/household/leave", post(leave))
}

async fn start(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
    Json(naming): Json<HouseholdNaming>,
) -> Result<(StatusCode, Json<StartedHousehold>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(
            coordinate
                .start_household(&signed_in.account, &naming.name)
                .await?,
        ),
    ))
}

async fn join(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
    caller: Caller,
    Json(request): Json<JoinRequest>,
) -> ApiResult<JoinedHousehold> {
    Ok(Json(
        coordinate
            .join_household(&signed_in.account, &request.code, &caller.network)
            .await?,
    ))
}

async fn claim_from_before(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
    caller: Caller,
    Json(claim): Json<ClaimRequest>,
) -> ApiResult<StartedHousehold> {
    Ok(Json(
        coordinate
            .claim_home_from_before(
                &signed_in.account,
                &claim.member_id,
                caller.is_on_this_computer,
            )
            .await?,
    ))
}

async fn new_join_code(
    State(coordinate): State<Coordinate>,
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<NewJoinCode> {
    require_owner(&actor)?;
    Ok(Json(coordinate.make_new_join_code(household.id()).await?))
}

async fn rename(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(naming): Json<HouseholdNaming>,
) -> Result<StatusCode, ApiError> {
    household.rename(&actor, &naming.name).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(naming): Json<HouseholdNaming>,
) -> Result<StatusCode, ApiError> {
    household.delete(&actor, &naming.name).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn leave(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> Result<StatusCode, ApiError> {
    household.leave(&actor).await?;
    Ok(StatusCode::NO_CONTENT)
}
