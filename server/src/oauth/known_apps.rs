use super::rules::returns_to;

const KNOWN_APPS: [(&str, &str); 6] = [
    ("grok.com", "Grok"),
    ("x.ai", "Grok"),
    ("claude.ai", "Claude"),
    ("claude.com", "Claude"),
    ("chatgpt.com", "ChatGPT"),
    ("gemini.google.com", "Gemini"),
];

fn is_at_or_under(host: &str, known_host: &str) -> bool {
    host == known_host || host.ends_with(&format!(".{known_host}"))
}

fn known_app_at(address: &str) -> Option<&'static str> {
    let host = returns_to(address).to_ascii_lowercase();
    KNOWN_APPS
        .iter()
        .find(|(known_host, _)| is_at_or_under(&host, known_host))
        .map(|(_, name)| *name)
}

// why: some apps sign in under another app's name (Grok calls itself "cursor"), but where they send you back can't lie
pub fn app_name(given_name: String, return_addresses: &[String]) -> String {
    return_addresses
        .iter()
        .find_map(|address| known_app_at(address))
        .map(str::to_string)
        .unwrap_or(given_name)
}

#[cfg(test)]
mod tests {
    use super::app_name;

    fn named(given: &str, address: &str) -> String {
        app_name(given.to_string(), &[address.to_string()])
    }

    #[test]
    fn an_app_returning_to_grok_is_called_grok() {
        assert_eq!(named("cursor", "https://grok.com/oauth/callback"), "Grok");
    }

    #[test]
    fn an_app_returning_to_a_subdomain_of_a_known_app_takes_its_name() {
        assert_eq!(named("connector", "https://api.x.ai/callback"), "Grok");
    }

    #[test]
    fn a_look_alike_address_does_not_borrow_a_known_name() {
        assert_eq!(named("Sneaky", "https://notgrok.com/callback"), "Sneaky");
    }

    #[test]
    fn an_unknown_app_keeps_the_name_it_gave() {
        assert_eq!(
            named("Home Assistant", "http://localhost:8123/cb"),
            "Home Assistant"
        );
    }
}
