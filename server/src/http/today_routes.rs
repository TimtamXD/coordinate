use axum::extract::Query;
use axum::routing::get;
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::ApiResult;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::today::model::{TodayOverview, TodayRequest};

pub fn routes() -> Router<Coordinate> {
    Router::new().route("/api/today", get(today))
}

async fn today(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Query(request): Query<TodayRequest>,
) -> ApiResult<TodayOverview> {
    Ok(Json(household.today(request.day).await?))
}
