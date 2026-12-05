use crate::platform::errors::HouseholdResult;
use crate::platform::text::cleaned_message;

pub const LONGEST_FEEDBACK_CHARACTERS: usize = 2000;

pub fn cleaned_feedback(message: &str) -> HouseholdResult<String> {
    cleaned_message(
        message,
        LONGEST_FEEDBACK_CHARACTERS,
        "2,000 characters at most.",
    )
}
