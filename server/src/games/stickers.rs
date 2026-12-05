use std::collections::{BTreeMap, BTreeSet};

use chrono::{NaiveDate, Timelike};

use super::model::Tick;

pub struct StickerKind {
    pub key: &'static str,
    pub title: &'static str,
    pub hint: &'static str,
}

pub struct StickerFacts {
    pub ticks: Vec<Tick>,
    pub best_streak: u32,
    pub has_earned_a_treat: bool,
}

const EARLY_BIRD_BEFORE_HOUR: u32 = 8;
const EVENING_HELPER_FROM_HOUR: u32 = 21;

pub const STICKERS: [StickerKind; 9] = [
    StickerKind {
        key: "first_chore",
        title: "First chore",
        hint: "Tick off the household's first chore",
    },
    StickerKind {
        key: "ten_chores",
        title: "10 chores",
        hint: "10 chores ticked off together",
    },
    StickerKind {
        key: "fifty_chores",
        title: "50 chores",
        hint: "50 chores ticked off together",
    },
    StickerKind {
        key: "week_streak",
        title: "7-day streak",
        hint: "Keep the household streak going for 7 days",
    },
    StickerKind {
        key: "month_streak",
        title: "30-day streak",
        hint: "Keep the household streak going for 30 days",
    },
    StickerKind {
        key: "treat_earned",
        title: "Treat earned",
        hint: "Reach the team goal in a week",
    },
    StickerKind {
        key: "early_bird",
        title: "Early bird",
        hint: "A chore ticked off before 8 in the morning",
    },
    StickerKind {
        key: "evening_helper",
        title: "Evening helper",
        hint: "A chore ticked off after 9 at night",
    },
    StickerKind {
        key: "tag_team",
        title: "Tag team",
        hint: "Two people tick off chores on the same day",
    },
];

fn has_tag_team_day(ticks: &[Tick]) -> bool {
    let mut people_by_day: BTreeMap<NaiveDate, BTreeSet<&str>> = BTreeMap::new();
    for tick in ticks {
        people_by_day
            .entry(tick.happened_at.date())
            .or_default()
            .insert(tick.member_id.as_str());
    }
    people_by_day.values().any(|people| people.len() >= 2)
}

pub fn stickers_met(facts: &StickerFacts) -> Vec<&'static str> {
    let count = facts.ticks.len();
    let hours: Vec<u32> = facts
        .ticks
        .iter()
        .map(|tick| tick.happened_at.hour())
        .collect();
    let conditions = [
        ("first_chore", count >= 1),
        ("ten_chores", count >= 10),
        ("fifty_chores", count >= 50),
        ("week_streak", facts.best_streak >= 7),
        ("month_streak", facts.best_streak >= 30),
        ("treat_earned", facts.has_earned_a_treat),
        (
            "early_bird",
            hours.iter().any(|hour| *hour < EARLY_BIRD_BEFORE_HOUR),
        ),
        (
            "evening_helper",
            hours.iter().any(|hour| *hour >= EVENING_HELPER_FROM_HOUR),
        ),
        ("tag_team", has_tag_team_day(&facts.ticks)),
    ];
    conditions
        .into_iter()
        .filter(|(_, is_met)| *is_met)
        .map(|(key, _)| key)
        .collect()
}
