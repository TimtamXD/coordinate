use crate::platform::errors::HouseholdError;

pub const WORKED: &str = "ok";
pub const UNKNOWN_TOOL: &str = "unknown_tool";

pub fn problem_label(problem: &HouseholdError) -> &'static str {
    match problem {
        HouseholdError::Invalid(_) => "invalid",
        HouseholdError::Unusable { .. } => "unusable_file",
        HouseholdError::NotFound(_) => "not_found",
        HouseholdError::NoMatch(_) => "no_match",
        HouseholdError::Conflict(_) => "conflict",
        HouseholdError::Unauthorised => "unauthorised",
        HouseholdError::NotSignedIn(_) => "not_signed_in",
        HouseholdError::NotInHousehold => "not_in_household",
        HouseholdError::Forbidden(_) => "forbidden",
        HouseholdError::ChooseAPlan(_) => "choose_a_plan",
        HouseholdError::Unavailable(_) => "unavailable",
        HouseholdError::TooMany(_) | HouseholdError::Paused { .. } => "too_many_tries",
        HouseholdError::Storage(_) | HouseholdError::Data(_) | HouseholdError::Corrupt(_) => {
            "server_problem"
        }
    }
}

pub fn label_for_status(status: u16) -> &'static str {
    match status {
        200..=399 => WORKED,
        401 => "unauthorised",
        403 => "forbidden",
        404 => "not_found",
        400..=499 => "rejected",
        _ => "server_problem",
    }
}
