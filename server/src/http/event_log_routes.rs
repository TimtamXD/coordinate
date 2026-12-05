use axum::routing::get;
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::ApiResult;
use crate::coordinate::Coordinate;
use crate::event_log::model::LoggedEvent;
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new().route("/api/event-log", get(event_log))
}

async fn event_log(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<Vec<LoggedEvent>> {
    Ok(Json(household.event_log(&actor).await?))
}
