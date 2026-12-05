use chrono::Duration;

use super::model::AttemptLimit;

pub const SIGN_IN_BY_EMAIL_AND_NETWORK: AttemptLimit = AttemptLimit {
    purpose: "sign-in",
    most: 5,
    within: Duration::minutes(15),
};

pub const RESET_BY_EMAIL_AND_NETWORK: AttemptLimit = AttemptLimit {
    purpose: "reset",
    most: 5,
    within: Duration::minutes(15),
};

pub const SIGN_UP_BY_NETWORK: AttemptLimit = AttemptLimit {
    purpose: "sign-up",
    most: 5,
    within: Duration::hours(1),
};

pub const WRONG_CODES_BY_ACCOUNT: AttemptLimit = AttemptLimit {
    purpose: "join-account",
    most: 10,
    within: Duration::hours(1),
};

pub const WRONG_CODES_BY_NETWORK: AttemptLimit = AttemptLimit {
    purpose: "join-network",
    most: 10,
    within: Duration::hours(1),
};

pub const WRONG_CODES_EVERYWHERE: AttemptLimit = AttemptLimit {
    purpose: "join-everywhere",
    most: 1_000,
    within: Duration::hours(1),
};

pub const EVERYONE: &str = "everyone";
pub const ATTEMPTS_KEPT_FOR: Duration = Duration::days(1);

pub const APP_REGISTRATIONS_BY_NETWORK: AttemptLimit = AttemptLimit {
    purpose: "oauth-register",
    most: 20,
    within: Duration::hours(1),
};
