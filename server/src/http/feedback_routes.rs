use axum::extract::{DefaultBodyLimit, Path};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::coordinate::Coordinate;
use crate::feedback::model::{FeedbackDraft, SentFeedback};
use crate::members::access::HouseholdAccess;

const LARGEST_FEEDBACK_REQUEST_BYTES: usize = 16 * 1024;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/feedback", get(my_feedback).post(send_feedback))
        .route("/api/feedback/{feedback_id}", delete(delete_feedback))
        .layer(DefaultBodyLimit::max(LARGEST_FEEDBACK_REQUEST_BYTES))
}

async fn my_feedback(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<Vec<SentFeedback>> {
    Ok(Json(household.my_feedback(&actor).await?))
}

async fn send_feedback(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<FeedbackDraft>,
) -> Result<StatusCode, ApiError> {
    household.send_feedback(&actor, draft).await?;
    Ok(StatusCode::CREATED)
}

async fn delete_feedback(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(feedback_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.delete_my_feedback(&actor, &feedback_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
