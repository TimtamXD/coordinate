use crate::platform::errors::{HouseholdResult, invalid};

const SHORTEST_PASSWORD: usize = 12;
const LONGEST_PASSWORD: usize = 128;
const LONGEST_EMAIL: usize = 254;
const LONGEST_NAME: usize = 60;

pub fn tidy_email(email: &str) -> HouseholdResult<String> {
    let email = email.trim().to_lowercase();
    let looks_like_an_email = email.len() <= LONGEST_EMAIL
        && email.split_once('@').is_some_and(|(person, domain)| {
            !person.is_empty() && domain.contains('.') && !domain.contains('@')
        });
    if !looks_like_an_email {
        return invalid("That doesn't look like an email address");
    }
    Ok(email)
}

pub fn checked_password(password: &str) -> HouseholdResult<&str> {
    let length = password.chars().count();
    if length < SHORTEST_PASSWORD {
        return invalid("Use a password of at least 12 characters");
    }
    if length > LONGEST_PASSWORD {
        return invalid("Use a password of at most 128 characters");
    }
    Ok(password)
}

pub fn tidy_name(name: &str, message: &str) -> HouseholdResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return invalid(message);
    }
    if name.chars().count() > LONGEST_NAME {
        return invalid("Use a name of at most 60 characters");
    }
    Ok(name.to_string())
}

pub fn tidy_recovery_code(code: &str) -> String {
    let letters: String = code
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|letter| letter.to_ascii_uppercase())
        .collect();
    letters
        .as_bytes()
        .chunks(4)
        .map(|group| String::from_utf8_lossy(group).to_string())
        .collect::<Vec<_>>()
        .join("-")
}
