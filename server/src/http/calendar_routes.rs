use axum::Router;
use axum::extract::{Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use axum::routing::get;

use super::errors::ApiError;
use crate::calendar::ics::calendar_feed;
use crate::household::Household;
use crate::platform::errors::HouseholdError;

const ICS_SUFFIX: &str = ".ics";

pub fn routes() -> Router<Household> {
    Router::new().route("/calendar/{feed_name}", get(feed))
}

async fn feed(
    State(household): State<Household>,
    Path(feed_name): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let token = feed_name
        .strip_suffix(ICS_SUFFIX)
        .ok_or_else(|| HouseholdError::NotFound("That calendar".into()))?;
    let member = household.member_for_calendar(token).await?;
    let chores = household.chores_for_member(&member.id).await?;
    let body = calendar_feed(&format!("{}'s chores", member.name), &chores);
    Ok(([(CONTENT_TYPE, "text/calendar; charset=utf-8")], body))
}
