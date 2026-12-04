use chrono::NaiveDateTime;
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::model::{ActivityEntry, Change};
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;

const RECENT_ACTIVITY_LIMIT: i64 = 50;
const ENTRY_QUERY: &str = "SELECT activity.id, activity.member_id, members.name, activity.agent, activity.summary, activity.record_kind, activity.record_id, activity.before_body, activity.happened_at, activity.undone_at FROM activity JOIN members ON members.id = activity.member_id";

fn entry_from_row(row: &Row<'_>) -> rusqlite::Result<ActivityEntry> {
    let record_kind: String = row.get(5)?;
    Ok(ActivityEntry {
        id: row.get(0)?,
        member_id: row.get(1)?,
        member_name: row.get(2)?,
        agent: row.get(3)?,
        summary: row.get(4)?,
        record_kind: serde_json::from_value(serde_json::Value::String(record_kind))
            .map_err(|problem| rusqlite::Error::ToSqlConversionFailure(Box::new(problem)))?,
        record_id: row.get(6)?,
        before_body: row.get(7)?,
        happened_at: row.get(8)?,
        undone_at: row.get(9)?,
    })
}

pub fn record_change(
    connection: &Connection,
    actor: &Actor,
    change: Change<'_>,
    happened_at: NaiveDateTime,
) -> HouseholdResult<()> {
    let record_kind = serde_json::to_value(change.record_kind)?
        .as_str()
        .unwrap_or_default()
        .to_string();
    connection.execute(
        "INSERT INTO activity (id, member_id, agent, summary, record_kind, record_id, before_body, happened_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![new_id(), actor.member.id, actor.agent, change.summary, record_kind, change.record_id, change.before_body, happened_at],
    )?;
    Ok(())
}

pub fn recent_entries(connection: &Connection) -> HouseholdResult<Vec<ActivityEntry>> {
    let mut query = connection.prepare(&format!(
        "{ENTRY_QUERY} ORDER BY activity.rowid DESC LIMIT ?1"
    ))?;
    let entries = query
        .query_map(params![RECENT_ACTIVITY_LIMIT], entry_from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(entries)
}

pub fn entry_by_id(connection: &Connection, id: &str) -> HouseholdResult<Option<ActivityEntry>> {
    Ok(connection
        .query_row(
            &format!("{ENTRY_QUERY} WHERE activity.id = ?1"),
            params![id],
            entry_from_row,
        )
        .optional()?)
}

pub fn mark_undone(
    connection: &Connection,
    id: &str,
    undone_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection.execute(
        "UPDATE activity SET undone_at = ?1 WHERE id = ?2",
        params![undone_at, id],
    )?;
    Ok(())
}

pub fn has_newer_live_change(
    connection: &Connection,
    entry: &ActivityEntry,
) -> HouseholdResult<bool> {
    let newer: i64 = connection.query_row(
        "SELECT COUNT(*) FROM activity WHERE record_id = ?1 AND undone_at IS NULL AND rowid > (SELECT rowid FROM activity WHERE id = ?2)",
        params![entry.record_id, entry.id],
        |row| row.get(0),
    )?;
    Ok(newer > 0)
}
