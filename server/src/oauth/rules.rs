use sha2::{Digest, Sha256};

const LOOPBACK_HOSTS: [&str; 2] = ["localhost", "127.0.0.1"];
const SECURE_SCHEME: &str = "https://";
const LOOPBACK_SCHEME: &str = "http://";
const SHORTEST_VERIFIER: usize = 43;
const LONGEST_VERIFIER: usize = 128;
const LONGEST_APP_NAME: usize = 60;
const BASE64_URL_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

struct ReturnAddress<'address> {
    is_secure: bool,
    host: &'address str,
    port: Option<&'address str>,
    rest: &'address str,
}

fn split_return_address(address: &str) -> Option<ReturnAddress<'_>> {
    let (is_secure, after_scheme) = match address.strip_prefix(SECURE_SCHEME) {
        Some(after) => (true, after),
        None => (false, address.strip_prefix(LOOPBACK_SCHEME)?),
    };
    if address.contains('#') {
        return None;
    }
    let authority_end = after_scheme.find(['/', '?']).unwrap_or(after_scheme.len());
    let (authority, rest) = after_scheme.split_at(authority_end);
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    Some(ReturnAddress {
        is_secure,
        host,
        port,
        rest,
    })
}

fn is_loopback(address: &ReturnAddress<'_>) -> bool {
    !address.is_secure && LOOPBACK_HOSTS.contains(&address.host)
}

pub fn is_allowed_return_address(address: &str) -> bool {
    split_return_address(address)
        .is_some_and(|parts| !parts.host.is_empty() && (parts.is_secure || is_loopback(&parts)))
}

pub fn matches_registered(registered: &str, given: &str) -> bool {
    if registered == given {
        return true;
    }
    let (Some(registered), Some(given)) = (
        split_return_address(registered),
        split_return_address(given),
    ) else {
        return false;
    };
    is_loopback(&registered)
        && is_loopback(&given)
        && registered.host == given.host
        && registered.rest == given.rest
        && given
            .port
            .is_none_or(|port| port.chars().all(|digit| digit.is_ascii_digit()))
}

pub fn returns_to(address: &str) -> String {
    split_return_address(address)
        .map(|parts| parts.host.to_string())
        .unwrap_or_default()
}

fn is_invisible_formatting(character: char) -> bool {
    matches!(character, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

pub fn tidy_app_name(name: Option<&str>, fallback: &str) -> String {
    let tidy: String = name
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control() && !is_invisible_formatting(*character))
        .take(LONGEST_APP_NAME)
        .collect();
    let tidy = tidy.trim();
    if tidy.is_empty() {
        fallback.to_string()
    } else {
        tidy.to_string()
    }
}

fn base64_url(bytes: &[u8]) -> String {
    bytes
        .chunks(3)
        .flat_map(|chunk| {
            let joined = chunk
                .iter()
                .fold(0u32, |sum, byte| (sum << 8) | u32::from(*byte))
                << (8 * (3 - chunk.len()));
            let characters = chunk.len() + 1;
            (0..characters).map(move |index| {
                BASE64_URL_ALPHABET[((joined >> (18 - 6 * index)) & 63) as usize] as char
            })
        })
        .collect()
}

pub fn verifier_matches(challenge: &str, verifier: &str) -> bool {
    let length_is_allowed = (SHORTEST_VERIFIER..=LONGEST_VERIFIER).contains(&verifier.len());
    length_is_allowed && base64_url(&Sha256::digest(verifier.as_bytes())) == challenge
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_from_the_pkce_standard_matches() {
        assert!(verifier_matches(
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
            "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
        ));
    }

    #[test]
    fn claude_code_may_come_back_on_any_port_of_this_computer() {
        assert!(matches_registered(
            "http://localhost/callback",
            "http://localhost:3118/callback"
        ));
    }

    #[test]
    fn a_different_path_on_this_computer_is_not_the_registered_return_address() {
        assert!(!matches_registered(
            "http://localhost/callback",
            "http://localhost:3118/other"
        ));
    }

    #[test]
    fn a_web_return_address_must_match_exactly() {
        assert!(!matches_registered(
            "https://grok.com/oauth/callback",
            "https://grok.com/oauth/callback?extra=1"
        ));
    }

    #[test]
    fn return_addresses_with_a_user_part_are_refused() {
        assert!(!is_allowed_return_address(
            "https://grok.com@evil.example/callback"
        ));
    }

    #[test]
    fn an_app_name_cannot_hide_text_that_reverses_or_disguises_itself() {
        assert_eq!(
            tidy_app_name(Some("Grok\u{202E}evil\u{200B}"), "An AI app"),
            "Grokevil"
        );
    }

    #[test]
    fn an_app_name_is_kept_short_and_plain() {
        assert_eq!(tidy_app_name(Some("  Grok\u{0007}  "), "An AI app"), "Grok");
    }
}
