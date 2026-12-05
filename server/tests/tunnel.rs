use coordinate::launch::tunnel::tunnel_address_in;

#[test]
fn finds_the_public_address_in_cloudflareds_banner() {
    let line = "2026-12-05T00:01:02Z INF |  https://quiet-river-1234.trycloudflare.com                                   |";

    assert_eq!(
        tunnel_address_in(line),
        Some("https://quiet-river-1234.trycloudflare.com".to_string())
    );
}

#[test]
fn ignores_cloudflares_own_links_in_other_lines() {
    let line = "2026-12-05T00:01:01Z INF Requesting new quick Tunnel on trycloudflare.com... see https://www.cloudflare.com/website-terms/";

    assert_eq!(tunnel_address_in(line), None);
}
