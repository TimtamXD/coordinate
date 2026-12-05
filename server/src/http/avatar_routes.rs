use axum::http::StatusCode;
use axum::routing::put;
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::ApiError;
use crate::avatars::model::{AgentAvatarPick, AvatarPick};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/members/me/avatar", put(set_my_avatar))
        .route("/api/agents/avatar", put(set_agent_avatar))
}

async fn set_my_avatar(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(pick): Json<AvatarPick>,
) -> Result<StatusCode, ApiError> {
    household.set_person_avatar(&actor, &pick.avatar).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn set_agent_avatar(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(pick): Json<AgentAvatarPick>,
) -> Result<StatusCode, ApiError> {
    household
        .set_agent_avatar(&actor, &pick.agent, &pick.avatar)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
