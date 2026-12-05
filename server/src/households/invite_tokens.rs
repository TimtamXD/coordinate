const INVITE_PATH: &str = "/i/";
const TOKEN_LENGTH: usize = 32;

pub fn invite_token_in(typed: &str) -> Option<String> {
    let typed = typed.trim();
    let after_path = typed
        .rfind(INVITE_PATH)
        .map_or(typed, |start| &typed[start + INVITE_PATH.len()..]);
    let token = after_path.split(['/', '?', '#']).next().unwrap_or_default();
    let is_token = token.len() == TOKEN_LENGTH
        && token
            .chars()
            .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character));
    is_token.then(|| token.to_string())
}

pub fn token_from_signature(signature: &str) -> String {
    signature[..TOKEN_LENGTH].to_string()
}

#[cfg(test)]
mod tests {
    use super::invite_token_in;

    const TOKEN: &str = "3f9c2a7be1d04c6a8b5e9f0d1c2b3a4e";

    #[test]
    fn finds_the_token_in_a_whole_link() {
        assert_eq!(
            invite_token_in(&format!("https://home.example/i/{TOKEN}/")),
            Some(TOKEN.to_string())
        );
    }

    #[test]
    fn takes_a_bare_token_as_it_is() {
        assert_eq!(invite_token_in(TOKEN), Some(TOKEN.to_string()));
    }

    #[test]
    fn an_eight_digit_join_code_is_not_an_invite_link() {
        assert_eq!(invite_token_in("1234 5678"), None);
    }
}
