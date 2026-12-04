use chrono::NaiveDateTime;
use coordinate::calendar::ics::calendar_feed;
use coordinate::chores::model::{Cadence, Chore};

fn moment(text: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").expect("test time")
}

fn vacuum_on_saturday() -> Chore {
    Chore {
        id: "chore-1".into(),
        title: "Vacuum the lounge".into(),
        assignee_id: Some("alex".into()),
        cadence: Cadence::Weekly,
        minutes: 30,
        starts_at: Some(moment("2026-12-05 09:00")),
        done_at: None,
        created_by: "alex".into(),
        first_starts_at: None,
    }
}

#[test]
fn a_planned_chore_becomes_a_calendar_event_in_household_time() {
    let feed = calendar_feed("Alex's chores", &[vacuum_on_saturday()]);

    assert!(feed.contains("DTSTART:20261205T090000\r\n"));
}

#[test]
fn the_event_ends_after_the_chores_estimated_minutes() {
    let feed = calendar_feed("Alex's chores", &[vacuum_on_saturday()]);

    assert!(feed.contains("DTEND:20261205T093000\r\n"));
}

#[test]
fn a_weekly_chore_repeats_every_week_in_the_calendar() {
    let feed = calendar_feed("Alex's chores", &[vacuum_on_saturday()]);

    assert!(feed.contains("RRULE:FREQ=WEEKLY\r\n"));
}

#[test]
fn chores_without_a_time_are_left_out_of_the_calendar() {
    let mut unplanned = vacuum_on_saturday();
    unplanned.starts_at = None;

    let feed = calendar_feed("Alex's chores", &[unplanned]);

    assert!(!feed.contains("BEGIN:VEVENT"));
}

#[test]
fn commas_and_semicolons_in_a_chore_title_are_escaped() {
    let mut chore = vacuum_on_saturday();
    chore.title = "Bins; recycling, green".into();

    let feed = calendar_feed("Alex's chores", &[chore]);

    assert!(feed.contains("SUMMARY:Bins\\; recycling\\, green\r\n"));
}

#[test]
fn a_finished_one_off_chore_is_left_out_of_the_calendar() {
    let mut finished = vacuum_on_saturday();
    finished.cadence = Cadence::Once;
    finished.done_at = Some(moment("2026-12-05 09:40"));

    let feed = calendar_feed("Alex's chores", &[finished]);

    assert!(!feed.contains("BEGIN:VEVENT"));
}

#[test]
fn a_monthly_chore_on_the_31st_falls_on_the_last_day_of_shorter_months() {
    let mut chore = vacuum_on_saturday();
    chore.cadence = Cadence::Monthly;
    chore.starts_at = Some(moment("2027-01-31 18:00"));
    chore.first_starts_at = Some(moment("2027-01-31 18:00"));

    let feed = calendar_feed("Alex's chores", &[chore]);

    assert!(feed.contains("RRULE:FREQ=MONTHLY;BYMONTHDAY=28,29,30,31;BYSETPOS=-1\r\n"));
}
