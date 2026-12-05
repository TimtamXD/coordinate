use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::chores::model::{Chore, FairShare};
use crate::chores::requests::{ChoreChanges, ChoreDraft, DayRange};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/chores", get(list).post(add))
        .route("/api/chores/{chore_id}", patch(change).delete(remove))
        .route("/api/chores/{chore_id}/done", post(finish))
        .route("/api/fair-share", get(fair_share))
}

async fn list(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Query(range): Query<DayRange>,
) -> ApiResult<Vec<Chore>> {
    Ok(Json(household.chores(range).await?))
}

async fn add(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<ChoreDraft>,
) -> Result<(StatusCode, Json<Chore>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.add_chore(&actor, draft).await?),
    ))
}

async fn change(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(chore_id): Path<String>,
    Json(changes): Json<ChoreChanges>,
) -> ApiResult<Chore> {
    Ok(Json(
        household.change_chore(&actor, &chore_id, changes).await?,
    ))
}

async fn finish(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(chore_id): Path<String>,
) -> ApiResult<Chore> {
    Ok(Json(household.finish_chore(&actor, &chore_id).await?))
}

async fn remove(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(chore_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.remove_chore(&actor, &chore_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn fair_share(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Query(range): Query<DayRange>,
) -> ApiResult<Vec<FairShare>> {
    Ok(Json(household.fair_share(range).await?))
}
