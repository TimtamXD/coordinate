use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};

use super::auth::SignedIn;
use super::errors::{ApiError, ApiResult};
use crate::feedback::model::{FeedbackDraft, SentFeedback};
use crate::household::Household;

const LARGEST_FEEDBACK_REQUEST_BYTES: usize = 16 * 1024;

pub fn routes() -> Router<Household> {
    Router::new()
        .route("/api/feedback", get(my_feedback).post(send_feedback))
        .route("/api/feedback/{feedback_id}", delete(delete_feedback))
        .layer(DefaultBodyLimit::max(LARGEST_FEEDBACK_REQUEST_BYTES))
}

async fn my_feedback(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
) -> ApiResult<Vec<SentFeedback>> {
    Ok(Json(household.my_feedback(&actor).await?))
}

async fn send_feedback(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
    Json(draft): Json<FeedbackDraft>,
) -> Result<StatusCode, ApiError> {
    household.send_feedback(&actor, draft).await?;
    Ok(StatusCode::CREATED)
}

async fn delete_feedback(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
    Path(feedback_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.delete_my_feedback(&actor, &feedback_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
