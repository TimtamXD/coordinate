use std::collections::BTreeSet;

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

pub struct DayHistory {
    pub done: BTreeSet<NaiveDate>,
    pub due: BTreeSet<NaiveDate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DayMark {
    Done,
    RestDay,
    NothingDue,
    Missed,
    StillToCome,
}

#[derive(Debug, Clone, Serialize)]
pub struct WeekDay {
    pub date: NaiveDate,
    pub mark: DayMark,
}

#[derive(Debug, Clone, Serialize)]
pub struct Streak {
    pub days_in_a_row: u32,
    pub best: u32,
    pub this_week: Vec<WeekDay>,
}

#[derive(Debug, Clone)]
pub struct Tick {
    pub member_id: String,
    pub happened_at: NaiveDateTime,
    pub minutes: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct TeamGoal {
    pub treat: String,
    pub goal_minutes: u32,
    pub minutes_done: u32,
    pub week_starts: NaiveDate,
    pub earned_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TeamGoalChange {
    pub treat: String,
    pub goal_minutes: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Sticker {
    pub key: &'static str,
    pub title: &'static str,
    pub hint: &'static str,
    pub earned_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub games_shown: bool,
    pub streak: Streak,
    pub team_goal: TeamGoal,
    pub stickers: Vec<Sticker>,
}
