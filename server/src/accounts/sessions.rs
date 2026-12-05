use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_optional, stored_time, time_column};

pub struct SessionRow {
    pub account_id: String,
    pub last_seen_at: NaiveDateTime,
}

fn session_from_row(row: &Row) -> HouseholdResult<SessionRow> {
    Ok(SessionRow {
        account_id: row.get(0)?,
        last_seen_at: time_column(row, 1)?,
    })
}

fn count_from_row(row: &Row) -> HouseholdResult<i64> {
    Ok(row.get(0)?)
}

pub async fn insert_session(
    connection: &Connection,
    token_hash: &str,
    account_id: &str,
    now: NaiveDateTime,
) -> HouseholdResult<()> {
    let now = stored_time(now);
    connection
        .execute(
            "INSERT INTO sessions (token_hash, account_id, created_at, last_seen_at) VALUES (?1, ?2, ?3, ?3)",
            params![token_hash, account_id, now],
        )
        .await?;
    Ok(())
}

pub async fn session_with(
    connection: &Connection,
    token_hash: &str,
) -> HouseholdResult<Option<SessionRow>> {
    fetch_optional(
        connection,
        "SELECT account_id, last_seen_at FROM sessions WHERE token_hash = ?1",
        params![token_hash],
        session_from_row,
    )
    .await
}

pub async fn mark_seen(
    connection: &Connection,
    token_hash: &str,
    now: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE sessions SET last_seen_at = ?1 WHERE token_hash = ?2",
            params![stored_time(now), token_hash],
        )
        .await?;
    Ok(())
}

pub async fn end_session(connection: &Connection, token_hash: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM sessions WHERE token_hash = ?1",
            params![token_hash],
        )
        .await?;
    Ok(())
}

pub async fn end_every_session(connection: &Connection, account_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM sessions WHERE account_id = ?1",
            params![account_id],
        )
        .await?;
    Ok(())
}

pub async fn end_other_sessions(
    connection: &Connection,
    account_id: &str,
    kept_token_hash: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM sessions WHERE account_id = ?1 AND token_hash <> ?2",
            params![account_id, kept_token_hash],
        )
        .await?;
    Ok(())
}

pub async fn session_count(connection: &Connection, account_id: &str) -> HouseholdResult<i64> {
    Ok(fetch_optional(
        connection,
        "SELECT COUNT(*) FROM sessions WHERE account_id = ?1",
        params![account_id],
        count_from_row,
    )
    .await?
    .unwrap_or(0))
}
