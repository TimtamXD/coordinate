use chrono::{NaiveDate, NaiveDateTime};
use coordinate::chores::model::{Cadence, Chore};
use coordinate::games::due_days::{due_days, planned_minutes};

fn moment(text: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").expect("test time")
}

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("test day")
}

fn chore(cadence: Cadence, first: &str, next: &str, minutes: u32) -> Chore {
    Chore {
        id: format!("chore-{first}"),
        title: "Vacuum the lounge".into(),
        assignee_id: None,
        cadence,
        minutes,
        starts_at: Some(moment(next)),
        done_at: None,
        created_by: "alex".into(),
        first_starts_at: Some(moment(first)),
    }
}

#[test]
fn a_weekly_chore_is_due_once_a_week_from_its_first_day() {
    let weekly = chore(Cadence::Weekly, "2026-11-21 09:00", "2026-12-12 09:00", 30);

    let due = due_days(&[weekly], day("2026-12-05"));

    assert_eq!(
        due.into_iter().collect::<Vec<_>>(),
        vec![day("2026-11-21"), day("2026-11-28"), day("2026-12-05")]
    );
}

#[test]
fn a_chore_with_no_time_is_never_due() {
    let mut unplanned = chore(Cadence::Once, "2026-11-21 09:00", "2026-11-21 09:00", 30);
    unplanned.starts_at = None;
    unplanned.first_starts_at = None;

    assert!(due_days(&[unplanned], day("2026-12-05")).is_empty());
}

#[test]
fn planned_minutes_add_up_every_chore_due_in_the_week() {
    let daily = chore(Cadence::Daily, "2026-12-03 08:00", "2026-12-05 08:00", 10);
    let once = chore(Cadence::Once, "2026-12-01 18:00", "2026-12-01 18:00", 45);
    let next_week = chore(Cadence::Once, "2026-12-08 18:00", "2026-12-08 18:00", 60);

    let minutes = planned_minutes(&[daily, once, next_week], day("2026-11-30"));

    assert_eq!(minutes, 4 * 10 + 45);
}
