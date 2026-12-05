use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::platform::errors::HouseholdError;

pub struct ApiError(pub HouseholdError);

impl From<HouseholdError> for ApiError {
    fn from(problem: HouseholdError) -> ApiError {
        ApiError(problem)
    }
}

pub fn status_for(problem: &HouseholdError) -> StatusCode {
    match problem {
        HouseholdError::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
        HouseholdError::NotFound(_) => StatusCode::NOT_FOUND,
        HouseholdError::Conflict(_) => StatusCode::CONFLICT,
        HouseholdError::Unauthorised => StatusCode::UNAUTHORIZED,
        HouseholdError::Forbidden(_) => StatusCode::FORBIDDEN,
        HouseholdError::TooMany(_) => StatusCode::TOO_MANY_REQUESTS,
        HouseholdError::Storage(_) | HouseholdError::Data(_) | HouseholdError::Corrupt(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            status_for(&self.0),
            Json(json!({ "error": self.0.to_string() })),
        )
            .into_response()
    }
}

pub type ApiResult<T> = Result<Json<T>, ApiError>;
