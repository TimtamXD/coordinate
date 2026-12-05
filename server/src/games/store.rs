use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime};
use libsql::{Connection, Row, params};

use super::model::{TeamGoalChange, Tick};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{
    fetch_all, fetch_optional, optional_time_column, stored_time, time_column,
};

const MINUTES_WHEN_UNKNOWN: u32 = 10;

pub struct GoalWeek {
    pub goal_minutes: u32,
    pub earned_at: Option<NaiveDateTime>,
}

fn minutes_before(before_body: Option<String>) -> u32 {
    before_body
        .and_then(|body| serde_json::from_str::<serde_json::Value>(&body).ok())
        .and_then(|chore| chore.get("minutes")?.as_u64())
        .and_then(|minutes| u32::try_from(minutes).ok())
        .filter(|minutes| *minutes > 0)
        .unwrap_or(MINUTES_WHEN_UNKNOWN)
}

fn tick_from_row(row: &Row) -> HouseholdResult<Tick> {
    Ok(Tick {
        member_id: row.get(0)?,
        happened_at: time_column(row, 1)?,
        minutes: minutes_before(row.get(2)?),
    })
}

pub async fn live_ticks(connection: &Connection, household_id: &str) -> HouseholdResult<Vec<Tick>> {
    fetch_all(
        connection,
        "SELECT member_id, happened_at, before_body FROM activity WHERE household_id = ?1 AND record_kind = 'chore' AND summary LIKE 'Ticked off:%' AND undone_at IS NULL",
        params![household_id],
        tick_from_row,
    )
    .await
}

fn goal_from_row(row: &Row) -> HouseholdResult<TeamGoalChange> {
    Ok(TeamGoalChange {
        treat: row.get(0)?,
        goal_minutes: row.get(1)?,
    })
}

pub async fn saved_goal(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Option<TeamGoalChange>> {
    fetch_optional(
        connection,
        "SELECT treat, goal_minutes FROM team_goals WHERE household_id = ?1",
        params![household_id],
        goal_from_row,
    )
    .await
}

pub async fn save_goal(
    connection: &Connection,
    household_id: &str,
    goal: &TeamGoalChange,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO team_goals (household_id, treat, goal_minutes) VALUES (?1, ?2, ?3)
             ON CONFLICT (household_id) DO UPDATE SET treat = excluded.treat, goal_minutes = excluded.goal_minutes",
            params![household_id, goal.treat.as_str(), goal.goal_minutes],
        )
        .await?;
    Ok(())
}

fn week_from_row(row: &Row) -> HouseholdResult<GoalWeek> {
    Ok(GoalWeek {
        goal_minutes: row.get(0)?,
        earned_at: optional_time_column(row, 1)?,
    })
}

pub async fn goal_week(
    connection: &Connection,
    household_id: &str,
    monday: NaiveDate,
) -> HouseholdResult<Option<GoalWeek>> {
    fetch_optional(
        connection,
        "SELECT goal_minutes, earned_at FROM team_goal_weeks WHERE household_id = ?1 AND week_starts = ?2",
        params![household_id, monday.to_string()],
        week_from_row,
    )
    .await
}

pub async fn set_week_goal(
    connection: &Connection,
    household_id: &str,
    monday: NaiveDate,
    goal_minutes: u32,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO team_goal_weeks (household_id, week_starts, goal_minutes) VALUES (?1, ?2, ?3)
             ON CONFLICT (household_id, week_starts) DO UPDATE SET goal_minutes = excluded.goal_minutes",
            params![household_id, monday.to_string(), goal_minutes],
        )
        .await?;
    Ok(())
}

pub async fn mark_week_earned(
    connection: &Connection,
    household_id: &str,
    monday: NaiveDate,
    now: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE team_goal_weeks SET earned_at = ?3 WHERE household_id = ?1 AND week_starts = ?2 AND earned_at IS NULL",
            params![household_id, monday.to_string(), stored_time(now)],
        )
        .await?;
    Ok(())
}

fn count_from_row(row: &Row) -> HouseholdResult<i64> {
    Ok(row.get(0)?)
}

pub async fn has_earned_a_treat(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<bool> {
    let earned = fetch_optional(
        connection,
        "SELECT COUNT(*) FROM team_goal_weeks WHERE household_id = ?1 AND earned_at IS NOT NULL",
        params![household_id],
        count_from_row,
    )
    .await?;
    Ok(earned.unwrap_or(0) > 0)
}

fn sticker_from_row(row: &Row) -> HouseholdResult<(String, NaiveDateTime)> {
    Ok((row.get(0)?, time_column(row, 1)?))
}

pub async fn earned_stickers(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<BTreeMap<String, NaiveDateTime>> {
    let earned = fetch_all(
        connection,
        "SELECT sticker, earned_at FROM stickers_earned WHERE household_id = ?1",
        params![household_id],
        sticker_from_row,
    )
    .await?;
    Ok(earned.into_iter().collect())
}

pub async fn save_sticker(
    connection: &Connection,
    household_id: &str,
    sticker: &str,
    now: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT OR IGNORE INTO stickers_earned (household_id, sticker, earned_at) VALUES (?1, ?2, ?3)",
            params![household_id, sticker, stored_time(now)],
        )
        .await?;
    Ok(())
}

fn shown_from_row(row: &Row) -> HouseholdResult<bool> {
    let shown: i64 = row.get(0)?;
    Ok(shown != 0)
}

pub async fn games_shown(connection: &Connection, member_id: &str) -> HouseholdResult<bool> {
    let shown = fetch_optional(
        connection,
        "SELECT games_shown FROM game_settings WHERE member_id = ?1",
        params![member_id],
        shown_from_row,
    )
    .await?;
    Ok(shown.unwrap_or(true))
}

pub async fn save_games_shown(
    connection: &Connection,
    member_id: &str,
    is_shown: bool,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO game_settings (member_id, games_shown) VALUES (?1, ?2)
             ON CONFLICT (member_id) DO UPDATE SET games_shown = excluded.games_shown",
            params![member_id, i64::from(is_shown)],
        )
        .await?;
    Ok(())
}
