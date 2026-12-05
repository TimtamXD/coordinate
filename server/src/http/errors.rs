use axum::Json;
use axum::http::StatusCode;
use axum::http::header::RETRY_AFTER;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::event_log::labels::problem_label;
use crate::event_log::model::ProblemLabel;
use crate::platform::errors::HouseholdError;

const SERVER_TROUBLE: &str = "Something went wrong on the server. Try again in a moment.";

pub struct ApiError(pub HouseholdError);

impl From<HouseholdError> for ApiError {
    fn from(problem: HouseholdError) -> ApiError {
        ApiError(problem)
    }
}

pub fn status_for(problem: &HouseholdError) -> StatusCode {
    match problem {
        HouseholdError::Invalid(_) | HouseholdError::Unusable { .. } => {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        HouseholdError::NotFound(_) | HouseholdError::NoMatch(_) => StatusCode::NOT_FOUND,
        HouseholdError::Conflict(_) => StatusCode::CONFLICT,
        HouseholdError::Unauthorised | HouseholdError::NotSignedIn(_) => StatusCode::UNAUTHORIZED,
        HouseholdError::Forbidden(_) | HouseholdError::NotInHousehold => StatusCode::FORBIDDEN,
        HouseholdError::TooMany(_) | HouseholdError::Paused { .. } => StatusCode::TOO_MANY_REQUESTS,
        HouseholdError::ChooseAPlan(_) => StatusCode::PAYMENT_REQUIRED,
        HouseholdError::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
        HouseholdError::Storage(_) | HouseholdError::Data(_) | HouseholdError::Corrupt(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let label = ProblemLabel(problem_label(&self.0));
        let mut response = response_for(self.0);
        response.extensions_mut().insert(label);
        response
    }
}

fn response_for(problem: HouseholdError) -> Response {
    let status = status_for(&problem);
    match problem {
            HouseholdError::Paused {
                message,
                retry_after_seconds,
            } => (
                status,
                [(RETRY_AFTER, retry_after_seconds.to_string())],
                Json(json!({ "error": message, "retry_after_seconds": retry_after_seconds })),
            )
                .into_response(),
            HouseholdError::ChooseAPlan(message) => (
                status,
                Json(json!({ "error": message, "code": "choose_a_plan" })),
            )
                .into_response(),
            HouseholdError::Unusable { code, message } => {
                (status, Json(json!({ "error": message, "code": code }))).into_response()
            }
            HouseholdError::NotInHousehold => (
                status,
                Json(json!({ "error": HouseholdError::NotInHousehold.to_string(), "code": "not_in_household" })),
            )
                .into_response(),
            problem if status == StatusCode::INTERNAL_SERVER_ERROR => {
                eprintln!("server problem: {problem}");
                (status, Json(json!({ "error": SERVER_TROUBLE }))).into_response()
            }
            problem => (status, Json(json!({ "error": problem.to_string() }))).into_response(),
        }
}

pub type ApiResult<T> = Result<Json<T>, ApiError>;
