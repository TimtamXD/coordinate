use std::collections::BTreeMap;

use chrono::{Days, Months, NaiveDateTime};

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
