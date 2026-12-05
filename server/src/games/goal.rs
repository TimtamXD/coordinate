use chrono::{Days, NaiveDate};

use super::model::{TeamGoalChange, Tick};
use crate::members::service::required_text;
use crate::platform::errors::{HouseholdResult, invalid};

pub const SMALLEST_GOAL_MINUTES: u32 = 15;
pub const BIGGEST_GOAL_MINUTES: u32 = 1200;
pub const GOAL_WHEN_NOTHING_PLANNED: u32 = 120;
pub const LONGEST_TREAT_NAME: usize = 40;
pub const STARTING_TREAT: &str = "A treat of your choice";

pub fn week_minutes(ticks: &[Tick], monday: NaiveDate) -> u32 {
    let next_monday = monday + Days::new(7);
    ticks
        .iter()
        .filter(|tick| {
            let day = tick.happened_at.date();
            day >= monday && day < next_monday
        })
        .map(|tick| tick.minutes)
        .sum()
}

pub fn starting_goal(planned_minutes: u32) -> u32 {
    if planned_minutes == 0 {
        return GOAL_WHEN_NOTHING_PLANNED;
    }
    planned_minutes.clamp(SMALLEST_GOAL_MINUTES, BIGGEST_GOAL_MINUTES)
}

pub fn checked_goal_change(change: TeamGoalChange) -> HouseholdResult<TeamGoalChange> {
    let treat = required_text(&change.treat, "Give the treat a name")?;
    if treat.chars().count() > LONGEST_TREAT_NAME {
        return invalid(format!(
            "Keep the treat's name to {LONGEST_TREAT_NAME} characters"
        ));
    }
    if !(SMALLEST_GOAL_MINUTES..=BIGGEST_GOAL_MINUTES).contains(&change.goal_minutes) {
        return invalid(format!(
            "Pick a goal between {SMALLEST_GOAL_MINUTES} and {BIGGEST_GOAL_MINUTES} minutes"
        ));
    }
    Ok(TeamGoalChange {
        treat,
        goal_minutes: change.goal_minutes,
    })
}
