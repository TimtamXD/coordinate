use crate::platform::errors::{HouseholdResult, invalid};

pub const LONGEST_FEEDBACK_CHARACTERS: usize = 2000;

const ZERO_WIDTH_AND_DIRECTION_MARKS: [char; 13] = [
    '\u{200B}', '\u{200C}', '\u{200D}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{202B}', '\u{202C}',
    '\u{202D}', '\u{202E}', '\u{2066}', '\u{2067}', '\u{2068}',
];
const OTHER_HIDDEN_MARKS: [char; 3] = ['\u{2069}', '\u{FEFF}', '\u{00AD}'];

fn is_hidden(character: char) -> bool {
    let is_layout = character == '\n' || character == '\t';
    (character.is_control() && !is_layout)
        || ZERO_WIDTH_AND_DIRECTION_MARKS.contains(&character)
        || OTHER_HIDDEN_MARKS.contains(&character)
}

pub fn cleaned_feedback(message: &str) -> HouseholdResult<String> {
    let visible: String = message
        .chars()
        .filter(|character| !is_hidden(*character))
        .collect();
    let trimmed = visible.trim();
    if trimmed.is_empty() {
        return invalid("Write a few words first.");
    }
    if trimmed.chars().count() > LONGEST_FEEDBACK_CHARACTERS {
        return invalid("2,000 characters at most.");
    }
    Ok(trimmed.to_string())
}
