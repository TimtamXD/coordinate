use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::agents::model::{AgentRename, HouseholdAgent};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/agents", get(agents))
        .route("/api/agents/rename", post(rename))
}

async fn agents(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<Vec<HouseholdAgent>> {
    Ok(Json(household.agents(&actor).await?))
}

async fn rename(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(rename): Json<AgentRename>,
) -> Result<StatusCode, ApiError> {
    household.rename_agent(&actor, rename).await?;
    Ok(StatusCode::NO_CONTENT)
}
