use std::collections::BTreeMap;

use chrono::{Datelike, Days, Months, NaiveDateTime};

use super::model::{Cadence, Chore, FairShare};

pub fn next_occurrence(cadence: Cadence, starts_at: NaiveDateTime) -> Option<NaiveDateTime> {
    match cadence {
        Cadence::Once => None,
        Cadence::Daily => starts_at.checked_add_days(Days::new(1)),
        Cadence::Weekly => starts_at.checked_add_days(Days::new(7)),
        Cadence::Fortnightly => starts_at.checked_add_days(Days::new(14)),
        Cadence::Monthly => starts_at.checked_add_months(Months::new(1)),
    }
}

pub fn next_monthly(first_starts_at: NaiveDateTime, starts_at: NaiveDateTime) -> NaiveDateTime {
    let months_since_first = (starts_at.year() - first_starts_at.year()) * 12
        + starts_at.month() as i32
        - first_starts_at.month() as i32;
    let months_ahead = u32::try_from(months_since_first + 1).unwrap_or(1);
    first_starts_at
        .checked_add_months(Months::new(months_ahead))
        .unwrap_or(starts_at)
}

pub fn next_time_for(chore: &Chore, starts_at: NaiveDateTime) -> Option<NaiveDateTime> {
    match (chore.cadence, chore.first_starts_at) {
        (Cadence::Monthly, Some(first_starts_at)) => Some(next_monthly(first_starts_at, starts_at)),
        _ => next_occurrence(chore.cadence, starts_at),
    }
}

pub fn fair_share(chores: &[Chore]) -> Vec<FairShare> {
    let mut shares: BTreeMap<&str, FairShare> = BTreeMap::new();
    for chore in chores {
        let Some(member_id) = chore.assignee_id.as_deref() else {
            continue;
        };
        let share = shares.entry(member_id).or_insert_with(|| FairShare {
            member_id: member_id.to_string(),
            chores: 0,
            minutes: 0,
        });
        share.chores += 1;
        share.minutes += chore.minutes;
    }
    shares.into_values().collect()
}
