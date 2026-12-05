use std::collections::BTreeSet;

use chrono::{Days, NaiveDate};

use crate::chores::model::Chore;
use crate::chores::schedule::next_time_for;

const MOST_OCCURRENCES: usize = 1000;

fn chore_days(chore: &Chore, until: NaiveDate) -> Vec<NaiveDate> {
    let Some(first) = chore.first_starts_at.or(chore.starts_at) else {
        return Vec::new();
    };
    let mut days = Vec::new();
    let mut next = Some(first);
    while let Some(moment) = next {
        if moment.date() > until || days.len() >= MOST_OCCURRENCES {
            break;
        }
        days.push(moment.date());
        next = next_time_for(chore, moment);
    }
    days
}

pub fn due_days(chores: &[Chore], until: NaiveDate) -> BTreeSet<NaiveDate> {
    chores
        .iter()
        .flat_map(|chore| chore_days(chore, until))
        .collect()
}

pub fn planned_minutes(chores: &[Chore], monday: NaiveDate) -> u32 {
    let sunday = monday + Days::new(6);
    chores
        .iter()
        .map(|chore| {
            let days_this_week = chore_days(chore, sunday)
                .into_iter()
                .filter(|day| *day >= monday)
                .count();
            chore.minutes * u32::try_from(days_this_week).unwrap_or(0)
        })
        .sum()
}
