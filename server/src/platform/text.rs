use std::ops::RangeInclusive;

use super::errors::{HouseholdResult, invalid};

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

fn without_hidden_characters(text: &str) -> String {
    text.chars()
        .filter(|character| !is_hidden(*character))
        .collect()
}

pub fn cleaned_message(message: &str, longest: usize, too_long: &str) -> HouseholdResult<String> {
    let visible = without_hidden_characters(message);
    let trimmed = visible.trim();
    if trimmed.is_empty() {
        return invalid("Write a few words first.");
    }
    if trimmed.chars().count() > longest {
        return invalid(too_long);
    }
    Ok(trimmed.to_string())
}
