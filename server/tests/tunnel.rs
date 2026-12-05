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

mod with_a_stand_in_for_cloudflared {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process::Child;
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use coordinate::coordinate::Coordinate;
    use coordinate::launch::tunnel::open_tunnel_with;
    use coordinate::members::model::TunnelStatus;
    use coordinate::platform::clock::FixedClock;
    use coordinate::platform::database::Database;

    const BANNER: &str = "INF |  https://quiet-river-1234.trycloudflare.com  |";

    fn stand_in_that_waits_before_printing() -> PathBuf {
        stand_in_script("sleep 5")
    }

    fn stand_in_that_prints_its_address_then(ending: &str) -> PathBuf {
        stand_in_script(&format!("echo '{BANNER}' >&2\n{ending}"))
    }

    fn stand_in_script(body: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("coordinate-tunnel-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).expect("folder");
        let program = folder.join("cloudflared");
        fs::write(&program, format!("#!/bin/sh\n{body}\n")).expect("script");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("chmod");
        program
    }

    fn close(tunnel: &mut Child) {
        tunnel.kill().ok();
        tunnel.wait().expect("the stand-in ends");
    }

    async fn household() -> Coordinate {
        Coordinate::start(
            Database::in_memory().await.expect("database"),
            FixedClock::at(chrono::Local::now().naive_local()),
        )
        .await
        .expect("coordinate")
    }

    fn wait_until(household: &Coordinate, expected: &TunnelStatus) -> TunnelStatus {
        let deadline = Instant::now() + Duration::from_secs(5);
        while household.tunnel() != *expected && Instant::now() < deadline {
            sleep(Duration::from_millis(20));
        }
        household.tunnel()
    }

    #[tokio::test]
    async fn the_tunnel_is_ready_with_its_address_once_cloudflared_prints_it() {
        let home = household().await;
        let program = stand_in_that_prints_its_address_then("sleep 5");

        let mut tunnel = open_tunnel_with(&program, &home, 7420).expect("tunnel");

        let ready = TunnelStatus::Ready {
            address: "https://quiet-river-1234.trycloudflare.com".into(),
        };
        let status = wait_until(&home, &ready);
        close(&mut tunnel);

        assert_eq!(status, ready);
    }

    #[tokio::test]
    async fn the_tunnel_is_opening_until_cloudflared_prints_its_address() {
        let home = household().await;
        let program = stand_in_that_waits_before_printing();

        let mut tunnel = open_tunnel_with(&program, &home, 7420).expect("tunnel");

        let status = home.tunnel();
        close(&mut tunnel);

        assert_eq!(status, TunnelStatus::Opening);
    }

    #[tokio::test]
    async fn the_tunnel_is_stopped_when_cloudflared_quits() {
        let home = household().await;
        let program = stand_in_that_prints_its_address_then("exit 1");

        let mut tunnel = open_tunnel_with(&program, &home, 7420).expect("tunnel");

        let status = wait_until(&home, &TunnelStatus::Stopped);
        close(&mut tunnel);

        assert_eq!(status, TunnelStatus::Stopped);
    }
}
