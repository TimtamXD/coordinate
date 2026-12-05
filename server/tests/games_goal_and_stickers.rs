use chrono::{NaiveDate, NaiveDateTime};
use coordinate::games::goal::{checked_goal_change, starting_goal, week_minutes};
use coordinate::games::model::{TeamGoalChange, Tick};
use coordinate::games::stickers::{STICKERS, StickerFacts, stickers_met};

fn moment(text: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").expect("test time")
}

fn tick(member: &str, at: &str, minutes: u32) -> Tick {
    Tick {
        member_id: member.into(),
        happened_at: moment(at),
        minutes,
    }
}

fn monday() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, 30).expect("monday")
}

fn facts(ticks: Vec<Tick>) -> StickerFacts {
    StickerFacts {
        ticks,
        best_streak: 0,
        has_earned_a_treat: false,
    }
}

#[test]
fn only_this_weeks_ticks_fill_the_team_goal() {
    let ticks = [
        tick("alex", "2026-11-29 20:00", 30),
        tick("alex", "2026-11-30 09:00", 20),
        tick("sam", "2026-12-06 21:00", 15),
        tick("sam", "2026-12-07 08:00", 60),
    ];

    assert_eq!(week_minutes(&ticks, monday()), 35);
}

#[test]
fn the_starting_goal_is_the_minutes_planned_for_the_week() {
    assert_eq!(starting_goal(180), 180);
}

#[test]
fn a_week_with_nothing_planned_starts_with_a_two_hour_goal() {
    assert_eq!(starting_goal(0), 120);
}

#[test]
fn the_starting_goal_stays_between_a_quarter_hour_and_twenty_hours() {
    assert_eq!(starting_goal(5), 15);
    assert_eq!(starting_goal(5000), 1200);
}

#[test]
fn a_treat_needs_a_name_of_up_to_forty_characters() {
    let blank = checked_goal_change(TeamGoalChange {
        treat: "  ".into(),
        goal_minutes: 120,
    });
    let long = checked_goal_change(TeamGoalChange {
        treat: "x".repeat(41),
        goal_minutes: 120,
    });

    assert!(blank.is_err());
    assert!(long.is_err());
}

#[test]
fn a_goal_must_be_between_fifteen_minutes_and_twenty_hours() {
    let tiny = checked_goal_change(TeamGoalChange {
        treat: "Takeaway".into(),
        goal_minutes: 10,
    });
    let huge = checked_goal_change(TeamGoalChange {
        treat: "Takeaway".into(),
        goal_minutes: 1201,
    });

    assert!(tiny.is_err());
    assert!(huge.is_err());
}

#[test]
fn a_good_goal_keeps_its_treat_name_tidy() {
    let change = checked_goal_change(TeamGoalChange {
        treat: "  Takeaway Friday ".into(),
        goal_minutes: 240,
    })
    .expect("valid goal");

    assert_eq!(change.treat, "Takeaway Friday");
}

#[test]
fn the_first_tick_earns_the_first_chore_sticker() {
    let met = stickers_met(&facts(vec![tick("alex", "2026-12-05 10:00", 30)]));

    assert!(met.contains(&"first_chore"));
    assert!(!met.contains(&"ten_chores"));
}

#[test]
fn ten_ticks_across_the_household_earn_ten_chores() {
    let ticks = (0..10)
        .map(|hour| {
            tick(
                if hour % 2 == 0 { "alex" } else { "sam" },
                &format!("2026-12-05 1{hour}:00"),
                10,
            )
        })
        .collect();

    let met = stickers_met(&facts(ticks));

    assert!(met.contains(&"ten_chores"));
}

#[test]
fn a_chore_before_eight_earns_early_bird_and_after_nine_at_night_earns_evening_helper() {
    let met = stickers_met(&facts(vec![
        tick("alex", "2026-12-05 07:30", 10),
        tick("alex", "2026-12-05 21:15", 10),
    ]));

    assert!(met.contains(&"early_bird"));
    assert!(met.contains(&"evening_helper"));
}

#[test]
fn two_people_ticking_on_the_same_day_earn_tag_team() {
    let met = stickers_met(&facts(vec![
        tick("alex", "2026-12-05 09:00", 10),
        tick("sam", "2026-12-05 18:00", 10),
    ]));

    assert!(met.contains(&"tag_team"));
}

#[test]
fn one_person_ticking_twice_is_not_a_tag_team() {
    let met = stickers_met(&facts(vec![
        tick("alex", "2026-12-05 09:00", 10),
        tick("alex", "2026-12-05 18:00", 10),
    ]));

    assert!(!met.contains(&"tag_team"));
}

#[test]
fn streak_and_treat_stickers_follow_the_best_streak_and_earned_treats() {
    let met = stickers_met(&StickerFacts {
        ticks: vec![],
        best_streak: 30,
        has_earned_a_treat: true,
    });

    assert!(met.contains(&"week_streak"));
    assert!(met.contains(&"month_streak"));
    assert!(met.contains(&"treat_earned"));
}

#[test]
fn every_sticker_has_a_title_and_a_hint_that_names_nobody() {
    for sticker in STICKERS {
        assert!(!sticker.title.is_empty());
        assert!(!sticker.hint.is_empty());
        assert!(!sticker.hint.contains("you did") && !sticker.hint.contains("who"));
    }
}
