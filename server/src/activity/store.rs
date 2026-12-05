use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{ActivityEntry, Change};
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::rows::{
    fetch_all, fetch_optional, optional_time_column, stored_time, time_column,
};

const RECENT_ACTIVITY_LIMIT: i64 = 50;
const ENTRY_QUERY: &str = "SELECT activity.id, activity.member_id, members.name, COALESCE(agent_nicknames.nickname, activity.agent), activity.summary, activity.record_kind, activity.record_id, activity.before_body, activity.happened_at, activity.undone_at FROM activity JOIN members ON members.id = activity.member_id LEFT JOIN agent_nicknames ON agent_nicknames.member_id = activity.member_id AND agent_nicknames.agent_name = activity.agent";

fn entry_from_row(row: &Row) -> HouseholdResult<ActivityEntry> {
    let record_kind: String = row.get(5)?;
    Ok(ActivityEntry {
        id: row.get(0)?,
        member_id: row.get(1)?,
        member_name: row.get(2)?,
        agent: row.get(3)?,
        summary: row.get(4)?,
        record_kind: serde_json::from_value(serde_json::Value::String(record_kind))?,
        record_id: row.get(6)?,
        before_body: row.get(7)?,
        happened_at: time_column(row, 8)?,
        undone_at: optional_time_column(row, 9)?,
    })
}

fn count_from_row(row: &Row) -> HouseholdResult<i64> {
    Ok(row.get(0)?)
}

pub async fn record_change(
    connection: &Connection,
    household_id: &str,
    actor: &Actor,
    change: Change<'_>,
    happened_at: NaiveDateTime,
) -> HouseholdResult<()> {
    let record_kind = serde_json::to_value(change.record_kind)?
        .as_str()
        .unwrap_or_default()
        .to_string();
    connection.execute(
        "INSERT INTO activity (id, household_id, member_id, agent, summary, record_kind, record_id, before_body, happened_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![new_id(), household_id, actor.member.id.as_str(), actor.agent.clone(), change.summary, record_kind, change.record_id, change.before_body, stored_time(happened_at)],
    ).await?;
    Ok(())
}

pub async fn recent_entries(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<ActivityEntry>> {
    let statement = format!(
        "{ENTRY_QUERY} WHERE activity.household_id = ?2 ORDER BY activity.rowid DESC LIMIT ?1"
    );
    fetch_all(
        connection,
        &statement,
        params![RECENT_ACTIVITY_LIMIT, household_id],
        entry_from_row,
    )
    .await
}

pub async fn entry_by_id(
    connection: &Connection,
    household_id: &str,
    id: &str,
) -> HouseholdResult<Option<ActivityEntry>> {
    let statement = format!("{ENTRY_QUERY} WHERE activity.id = ?1 AND activity.household_id = ?2");
    fetch_optional(
        connection,
        &statement,
        params![id, household_id],
        entry_from_row,
    )
    .await
}

pub async fn mark_undone(
    connection: &Connection,
    id: &str,
    undone_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE activity SET undone_at = ?1 WHERE id = ?2",
            params![stored_time(undone_at), id],
        )
        .await?;
    Ok(())
}

pub async fn has_newer_live_change(
    connection: &Connection,
    entry: &ActivityEntry,
) -> HouseholdResult<bool> {
    let newer = fetch_optional(
        connection,
        "SELECT COUNT(*) FROM activity WHERE record_id = ?1 AND undone_at IS NULL AND rowid > (SELECT rowid FROM activity WHERE id = ?2)",
        params![entry.record_id.as_str(), entry.id.as_str()],
        count_from_row,
    )
    .await?
    .ok_or_else(|| HouseholdError::Corrupt("count returned no row".into()))?;
    Ok(newer > 0)
}
