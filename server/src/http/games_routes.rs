use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use serde::Deserialize;

use super::auth::InHousehold;
use super::errors::ApiError;
use crate::coordinate::Coordinate;
use crate::games::model::{Progress, TeamGoalChange};
use crate::members::access::HouseholdAccess;

#[derive(Debug, Deserialize)]
struct GamesShown {
    shown: bool,
}

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/progress", get(progress))
        .route("/api/team-goal", put(set_team_goal))
        .route("/api/games-shown", put(show_games))
}

async fn progress(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> Result<Json<Progress>, ApiError> {
    Ok(Json(household.progress(&actor).await?))
}

async fn set_team_goal(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Json(change): Json<TeamGoalChange>,
) -> Result<StatusCode, ApiError> {
    household.set_team_goal(change).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn show_games(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(choice): Json<GamesShown>,
) -> Result<StatusCode, ApiError> {
    household.show_games(&actor, choice.shown).await?;
    Ok(StatusCode::NO_CONTENT)
}
