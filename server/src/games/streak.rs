use std::collections::BTreeSet;

use chrono::{Datelike, Days, NaiveDate};

use super::model::{DayHistory, DayMark, Streak, WeekDay};

const DAYS_IN_A_WEEK: u64 = 7;

pub fn monday_of(day: NaiveDate) -> NaiveDate {
    day - Days::new(u64::from(day.weekday().num_days_from_monday()))
}

struct Walk {
    run: u32,
    best: u32,
    rest_weeks: BTreeSet<NaiveDate>,
    marks: Vec<WeekDay>,
}

fn mark_for(history: &DayHistory, walk: &mut Walk, date: NaiveDate, today: NaiveDate) -> DayMark {
    if history.done.contains(&date) {
        walk.run += 1;
        walk.best = walk.best.max(walk.run);
        return DayMark::Done;
    }
    if date >= today {
        return DayMark::StillToCome;
    }
    if !history.due.contains(&date) {
        return DayMark::NothingDue;
    }
    if walk.rest_weeks.insert(monday_of(date)) {
        return DayMark::RestDay;
    }
    walk.run = 0;
    DayMark::Missed
}

pub fn household_streak(history: &DayHistory, today: NaiveDate) -> Streak {
    let this_monday = monday_of(today);
    let first_day = history
        .due
        .iter()
        .chain(history.done.iter())
        .min()
        .copied()
        .unwrap_or(today)
        .min(this_monday);
    let last_day = this_monday + Days::new(DAYS_IN_A_WEEK - 1);
    let mut walk = Walk {
        run: 0,
        best: 0,
        rest_weeks: BTreeSet::new(),
        marks: Vec::new(),
    };
    for date in first_day.iter_days().take_while(|date| *date <= last_day) {
        let mark = mark_for(history, &mut walk, date, today);
        if date >= this_monday {
            walk.marks.push(WeekDay { date, mark });
        }
    }
    Streak {
        days_in_a_row: walk.run,
        best: walk.best,
        this_week: walk.marks,
    }
}
