use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::avatars::model::{AgentLook, AvatarPick};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/members/me/avatar", put(set_my_avatar))
        .route("/api/agents", get(agents))
        .route("/api/agents/{agent_name}/avatar", put(set_agent_avatar))
}

async fn set_my_avatar(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(pick): Json<AvatarPick>,
) -> Result<StatusCode, ApiError> {
    household.set_person_avatar(&actor, &pick.avatar).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn agents(InHousehold(access): InHousehold) -> ApiResult<Vec<AgentLook>> {
    Ok(Json(access.household.agents().await?))
}

async fn set_agent_avatar(
    InHousehold(access): InHousehold,
    Path(agent_name): Path<String>,
    Json(pick): Json<AvatarPick>,
) -> Result<StatusCode, ApiError> {
    access
        .household
        .set_agent_avatar(&agent_name, &pick.avatar)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
