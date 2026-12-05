use std::collections::BTreeSet;

use chrono::{NaiveDate, NaiveDateTime};
use libsql::Connection;

use super::due_days::{due_days, planned_minutes};
use super::goal::{STARTING_TREAT, checked_goal_change, starting_goal, week_minutes};
use super::model::{DayHistory, Progress, Sticker, Streak, TeamGoal, TeamGoalChange, Tick};
use super::stickers::{STICKERS, StickerFacts, stickers_met};
use super::store::{
    GoalWeek, earned_stickers, games_shown, goal_week, has_earned_a_treat, live_ticks,
    mark_week_earned, save_games_shown, save_goal, save_sticker, saved_goal, set_week_goal,
};
use super::streak::{household_streak, monday_of};
use crate::chores::model::Chore;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::platform::records::{RecordKind, load_all};

struct Today {
    date: NaiveDate,
    now: NaiveDateTime,
}

impl Household {
    pub async fn progress(&self, actor: &Actor) -> HouseholdResult<Progress> {
        let connection = self.database.lock().await;
        let today = Today {
            now: self.clock.now(),
            date: self.clock.now().date(),
        };
        let chores: Vec<Chore> = load_all(&connection, &self.id, RecordKind::Chore).await?;
        let ticks = live_ticks(&connection, &self.id).await?;
        let streak = streak_from(&chores, &ticks, today.date);
        let team_goal = self
            .this_weeks_goal(&connection, &chores, &ticks, &today)
            .await?;
        let stickers = self
            .sticker_book(&connection, ticks, &streak, today.now)
            .await?;
        Ok(Progress {
            games_shown: games_shown(&connection, &actor.member.id).await?,
            streak,
            team_goal,
            stickers,
        })
    }

    pub async fn set_team_goal(&self, change: TeamGoalChange) -> HouseholdResult<()> {
        let goal = checked_goal_change(change)?;
        let monday = monday_of(self.clock.now().date());
        let connection = self.database.lock().await;
        save_goal(&connection, &self.id, &goal).await?;
        set_week_goal(&connection, &self.id, monday, goal.goal_minutes).await
    }

    pub async fn show_games(&self, actor: &Actor, is_shown: bool) -> HouseholdResult<()> {
        save_games_shown(&*self.database.lock().await, &actor.member.id, is_shown).await
    }

    async fn this_weeks_goal(
        &self,
        connection: &Connection,
        chores: &[Chore],
        ticks: &[Tick],
        today: &Today,
    ) -> HouseholdResult<TeamGoal> {
        let monday = monday_of(today.date);
        let saved = saved_goal(connection, &self.id).await?;
        let week = match goal_week(connection, &self.id, monday).await? {
            Some(week) => week,
            None => {
                let goal_minutes = saved.as_ref().map_or_else(
                    || starting_goal(planned_minutes(chores, monday)),
                    |goal| goal.goal_minutes,
                );
                set_week_goal(connection, &self.id, monday, goal_minutes).await?;
                GoalWeek {
                    goal_minutes,
                    earned_at: None,
                }
            }
        };
        let minutes_done = week_minutes(ticks, monday);
        if week.earned_at.is_none() && minutes_done >= week.goal_minutes {
            mark_week_earned(connection, &self.id, monday, today.now).await?;
        }
        let earned_at = week
            .earned_at
            .or((minutes_done >= week.goal_minutes).then_some(today.now));
        Ok(TeamGoal {
            treat: saved.map_or_else(|| STARTING_TREAT.to_string(), |goal| goal.treat),
            goal_minutes: week.goal_minutes,
            minutes_done,
            week_starts: monday,
            earned_at,
        })
    }

    async fn sticker_book(
        &self,
        connection: &Connection,
        ticks: Vec<Tick>,
        streak: &Streak,
        now: NaiveDateTime,
    ) -> HouseholdResult<Vec<Sticker>> {
        let facts = StickerFacts {
            ticks,
            best_streak: streak.best,
            has_earned_a_treat: has_earned_a_treat(connection, &self.id).await?,
        };
        for key in stickers_met(&facts) {
            save_sticker(connection, &self.id, key, now).await?;
        }
        let earned = earned_stickers(connection, &self.id).await?;
        Ok(STICKERS
            .iter()
            .map(|kind| Sticker {
                key: kind.key,
                title: kind.title,
                hint: kind.hint,
                earned_at: earned.get(kind.key).copied(),
            })
            .collect())
    }
}

fn streak_from(chores: &[Chore], ticks: &[Tick], today: NaiveDate) -> Streak {
    let done: BTreeSet<NaiveDate> = ticks.iter().map(|tick| tick.happened_at.date()).collect();
    let mut due = due_days(chores, today);
    due.extend(done.iter().copied());
    household_streak(&DayHistory { done, due }, today)
}
