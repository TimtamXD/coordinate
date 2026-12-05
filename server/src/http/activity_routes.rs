use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::activity::model::ActivityEntry;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::notes::model::{ConversationNote, NoteDraft};

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/activity", get(activity))
        .route("/api/activity/{entry_id}/undo", post(undo))
        .route("/api/notes", get(notes).post(post_note))
}

async fn activity(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<ActivityEntry>> {
    Ok(Json(household.activity().await?))
}

async fn undo(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Path(entry_id): Path<String>,
) -> ApiResult<ActivityEntry> {
    Ok(Json(household.undo(&entry_id).await?))
}

async fn notes(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<ConversationNote>> {
    Ok(Json(household.notes().await?))
}

async fn post_note(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<NoteDraft>,
) -> Result<StatusCode, ApiError> {
    household.post_note(&actor, draft).await?;
    Ok(StatusCode::CREATED)
}
