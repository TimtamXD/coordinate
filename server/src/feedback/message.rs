use std::ops::RangeInclusive;

use crate::platform::errors::{HouseholdResult, invalid};

pub const LONGEST_FEEDBACK_CHARACTERS: usize = 2000;

const INVISIBLE_FORMATTING_MARKS: [RangeInclusive<char>; 9] = [
    '\u{00AD}'..='\u{00AD}',
    '\u{061C}'..='\u{061C}',
    '\u{180E}'..='\u{180E}',
    '\u{200B}'..='\u{200F}',
    '\u{202A}'..='\u{202E}',
    '\u{2060}'..='\u{206F}',
    '\u{FEFF}'..='\u{FEFF}',
    '\u{FFF9}'..='\u{FFFB}',
    '\u{E0000}'..='\u{E007F}',
];

fn is_hidden(character: char) -> bool {
    let is_layout = character == '\n' || character == '\t';
    (character.is_control() && !is_layout)
        || INVISIBLE_FORMATTING_MARKS
            .iter()
            .any(|marks| marks.contains(&character))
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
