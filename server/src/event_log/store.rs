use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{EventKind, LoggedEvent, NewEvent};
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::rows::{fetch_all, stored_time, time_column};

const RECENT_EVENTS_LIMIT: i64 = 200;

fn event_from_row(row: &Row) -> HouseholdResult<LoggedEvent> {
    let kind: String = row.get(1)?;
    let status: Option<i64> = row.get(4)?;
    let duration_ms: i64 = row.get(5)?;
    Ok(LoggedEvent {
        id: row.get(0)?,
        kind: EventKind::from_stored_name(&kind)
            .ok_or_else(|| HouseholdError::Corrupt(format!("event kind {kind}")))?,
        name: row.get(2)?,
        outcome: row.get(3)?,
        status: status.and_then(|code| u16::try_from(code).ok()),
        duration_ms: u64::try_from(duration_ms).unwrap_or_default(),
        member_id: row.get(6)?,
        agent: row.get(7)?,
        happened_at: time_column(row, 8)?,
    })
}

pub async fn record_event(
    connection: &Connection,
    event: &NewEvent,
    happened_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection.execute(
        "INSERT INTO event_log (id, kind, name, outcome, status, duration_ms, household_id, member_id, agent, happened_at) SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10 WHERE ?7 IS NULL OR EXISTS (SELECT 1 FROM households WHERE id = ?7)",
        params![
            new_id(),
            event.kind.stored_name(),
            event.name.as_str(),
            event.outcome,
            event.status.map(i64::from),
            i64::try_from(event.duration_ms).unwrap_or(i64::MAX),
            event.who_asked.household_id.clone(),
            event.who_asked.member_id.clone(),
            event.who_asked.agent.clone(),
            stored_time(happened_at)
        ],
    ).await?;
    Ok(())
}

pub async fn clear_events_before(
    connection: &Connection,
    cutoff: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM event_log WHERE happened_at < ?1",
            params![stored_time(cutoff)],
        )
        .await?;
    Ok(())
}

pub async fn recent_events(
    connection: &Connection,
    household_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<Vec<LoggedEvent>> {
    fetch_all(
        connection,
        "SELECT id, kind, name, outcome, status, duration_ms, member_id, agent, happened_at FROM event_log WHERE household_id = ?1 AND happened_at >= ?2 ORDER BY happened_at DESC, rowid DESC LIMIT ?3",
        params![household_id, stored_time(since), RECENT_EVENTS_LIMIT],
        event_from_row,
    )
    .await
}
