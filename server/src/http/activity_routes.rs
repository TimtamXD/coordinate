use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::SignedIn;
use super::errors::{ApiError, ApiResult};
use crate::activity::model::ActivityEntry;
use crate::household::Household;
use crate::notes::model::{ConversationNote, NoteDraft};

pub fn routes() -> Router<Household> {
    Router::new()
        .route("/api/activity", get(activity))
        .route("/api/activity/{entry_id}/undo", post(undo))
        .route("/api/notes", get(notes).post(post_note))
}

async fn activity(
    State(household): State<Household>,
    _signed_in: SignedIn,
) -> ApiResult<Vec<ActivityEntry>> {
    Ok(Json(household.activity().await?))
}

async fn undo(
    State(household): State<Household>,
    _signed_in: SignedIn,
    Path(entry_id): Path<String>,
) -> ApiResult<ActivityEntry> {
    Ok(Json(household.undo(&entry_id).await?))
}

async fn notes(
    State(household): State<Household>,
    _signed_in: SignedIn,
) -> ApiResult<Vec<ConversationNote>> {
    Ok(Json(household.notes().await?))
}

async fn post_note(
    State(household): State<Household>,
    SignedIn(actor): SignedIn,
    Json(draft): Json<NoteDraft>,
) -> Result<StatusCode, ApiError> {
    household.post_note(&actor, draft).await?;
    Ok(StatusCode::CREATED)
}
