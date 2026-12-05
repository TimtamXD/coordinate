use thiserror::Error;

#[derive(Debug, Error)]
pub enum HouseholdError {
    #[error("{0}")]
    Invalid(String),
    #[error("{0} was not found")]
    NotFound(String),
    #[error("{0}")]
    NoMatch(String),
    #[error("{0}")]
    Conflict(String),
    #[error("you need a valid key")]
    Unauthorised,
    #[error("{0}")]
    NotSignedIn(String),
    #[error("You're not in that household")]
    NotInHousehold,
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    TooMany(String),
    #[error("{message}")]
    Paused {
        message: String,
        retry_after_seconds: i64,
    },
    #[error("{0}")]
    ChooseAPlan(String),
    #[error("{0}")]
    Unavailable(String),
    #[error("{message}")]
    Unusable { code: &'static str, message: String },
    #[error("storage problem: {0}")]
    Storage(#[from] libsql::Error),
    #[error("stored data problem: {0}")]
    Corrupt(String),
    #[error("data problem: {0}")]
    Data(#[from] serde_json::Error),
}

pub type HouseholdResult<T> = Result<T, HouseholdError>;

pub fn invalid<T>(message: impl Into<String>) -> HouseholdResult<T> {
    Err(HouseholdError::Invalid(message.into()))
}
