use crate::platform::errors::{HouseholdResult, invalid};

pub const JOIN_CODE_DIGITS: usize = 8;

pub fn tidy_join_code(typed: &str) -> HouseholdResult<String> {
    let digits: String = typed
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '-')
        .collect();
    if digits.len() != JOIN_CODE_DIGITS || !digits.chars().all(|digit| digit.is_ascii_digit()) {
        return invalid("A join code is 8 digits");
    }
    Ok(digits)
}
