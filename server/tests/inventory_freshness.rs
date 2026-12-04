use chrono::NaiveDate;
use coordinate::inventory::freshness::{freshness_on, is_running_low};
use coordinate::inventory::model::Freshness;

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("test date")
}

#[test]
fn food_past_its_use_by_date_is_expired() {
    let today = day("2026-12-05");

    let freshness = freshness_on(Some(day("2026-12-04")), today);

    assert_eq!(freshness, Freshness::Expired);
}

#[test]
fn food_due_today_tomorrow_or_the_day_after_should_be_used_soon() {
    let today = day("2026-12-05");

    let due_dates = [day("2026-12-05"), day("2026-12-06"), day("2026-12-07")];

    assert_eq!(
        due_dates.map(|use_by| freshness_on(Some(use_by), today)),
        [Freshness::UseSoon, Freshness::UseSoon, Freshness::UseSoon]
    );
}

#[test]
fn food_due_in_three_days_or_more_is_fine() {
    let today = day("2026-12-05");

    let freshness = freshness_on(Some(day("2026-12-08")), today);

    assert_eq!(freshness, Freshness::Fine);
}

#[test]
fn food_without_a_use_by_date_has_no_date() {
    let freshness = freshness_on(None, day("2026-12-05"));

    assert_eq!(freshness, Freshness::NoDate);
}

#[test]
fn four_eggs_are_running_low_when_the_warning_level_is_four() {
    assert!(is_running_low(4.0, Some(4.0)));
}

#[test]
fn five_eggs_are_not_running_low_when_the_warning_level_is_four() {
    assert!(!is_running_low(5.0, Some(4.0)));
}

#[test]
fn an_item_with_no_warning_level_is_never_running_low() {
    assert!(!is_running_low(0.0, None));
}
