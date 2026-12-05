mod support;

use support::*;

#[tokio::test]
async fn a_due_reminder_goes_out_as_soon_as_anyone_uses_coordinate() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.alex_reminds_sam("Take the bins out", "2026-12-05T18:00")
        .await;
    home.clock_reaches("2026-12-05 18:00");

    home.as_alex("GET", "/api/chores", None).await;

    assert_eq!(
        home.sams_banner_texts(),
        vec!["Reminder from Alex: Take the bins out".to_string()]
    );
}

#[tokio::test]
async fn using_coordinate_never_sends_a_reminder_early() {
    let home = PingHome::set_up().await;
    home.sam_turns_on_banners().await;
    home.alex_reminds_sam("Take the bins out", "2026-12-05T18:00")
        .await;
    home.clock_reaches("2026-12-05 17:59");

    home.as_alex("GET", "/api/chores", None).await;

    assert_eq!(home.sams_banners().len(), 0);
}
