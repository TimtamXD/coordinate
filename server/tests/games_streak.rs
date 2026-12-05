use std::collections::BTreeSet;

use chrono::NaiveDate;
use coordinate::games::model::{DayHistory, DayMark};
use coordinate::games::streak::household_streak;

const SATURDAY: &str = "2026-12-05";

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("test day")
}

fn days(texts: &[&str]) -> BTreeSet<NaiveDate> {
    texts.iter().map(|text| day(text)).collect()
}

fn history(done: &[&str], due: &[&str]) -> DayHistory {
    DayHistory {
        done: days(done),
        due: days(due).union(&days(done)).copied().collect(),
    }
}

#[test]
fn a_household_that_has_never_ticked_anything_has_no_streak() {
    let streak = household_streak(&history(&[], &[]), day(SATURDAY));

    assert_eq!(streak.days_in_a_row, 0);
    assert_eq!(streak.best, 0);
}

#[test]
fn every_day_with_a_tick_in_a_row_adds_one() {
    let done = ["2026-12-03", "2026-12-04", "2026-12-05"];

    let streak = household_streak(&history(&done, &[]), day(SATURDAY));

    assert_eq!(streak.days_in_a_row, 3);
}

#[test]
fn today_is_not_judged_until_it_is_over() {
    let done = ["2026-12-03", "2026-12-04"];
    let due_today = ["2026-12-05"];

    let streak = household_streak(&history(&done, &due_today), day(SATURDAY));

    assert_eq!(streak.days_in_a_row, 2);
}

#[test]
fn a_day_with_nothing_due_neither_counts_nor_breaks_the_streak() {
    let done = ["2026-12-01", "2026-12-03"];

    let streak = household_streak(&history(&done, &[]), day("2026-12-04"));

    assert_eq!(streak.days_in_a_row, 2);
}

#[test]
fn the_first_missed_day_in_a_week_is_a_free_rest_day() {
    let done = ["2026-12-01", "2026-12-03"];
    let missed = ["2026-12-02"];

    let streak = household_streak(&history(&done, &missed), day("2026-12-04"));

    assert_eq!(streak.days_in_a_row, 2);
}

#[test]
fn a_second_missed_day_in_the_same_week_starts_a_new_streak() {
    let done = ["2026-11-30", "2026-12-03"];
    let missed = ["2026-12-01", "2026-12-02"];

    let streak = household_streak(&history(&done, &missed), day("2026-12-04"));

    assert_eq!(streak.days_in_a_row, 1);
}

#[test]
fn a_new_week_brings_a_new_rest_day() {
    let done = ["2026-11-28", "2026-11-30", "2026-12-02"];
    let missed = ["2026-11-29", "2026-12-01"];

    let streak = household_streak(&history(&done, &missed), day("2026-12-03"));

    assert_eq!(streak.days_in_a_row, 3);
}

#[test]
fn the_best_streak_is_kept_after_a_new_one_starts() {
    let done = [
        "2026-11-23",
        "2026-11-24",
        "2026-11-25",
        "2026-11-26",
        "2026-12-04",
    ];
    let missed = ["2026-11-27", "2026-11-28", "2026-12-01", "2026-12-02"];

    let streak = household_streak(&history(&done, &missed), day(SATURDAY));

    assert_eq!(streak.days_in_a_row, 1);
    assert_eq!(streak.best, 4);
}

#[test]
fn an_undone_tick_is_simply_not_in_the_done_days() {
    let done = ["2026-12-04"];
    let missed_after_undo = ["2026-12-03", "2026-12-02"];

    let streak = household_streak(&history(&done, &missed_after_undo), day(SATURDAY));

    assert_eq!(streak.days_in_a_row, 1);
}

#[test]
fn this_week_shows_each_day_from_monday_to_sunday() {
    let done = ["2026-11-30", "2026-12-02", "2026-12-04"];
    let missed = ["2026-12-01"];

    let streak = household_streak(&history(&done, &missed), day("2026-12-04"));

    let marks: Vec<DayMark> = streak
        .this_week
        .iter()
        .map(|week_day| week_day.mark)
        .collect();
    assert_eq!(
        marks,
        vec![
            DayMark::Done,
            DayMark::RestDay,
            DayMark::Done,
            DayMark::NothingDue,
            DayMark::Done,
            DayMark::StillToCome,
            DayMark::StillToCome,
        ]
    );
    assert_eq!(streak.this_week[0].date, day("2026-11-30"));
}
