use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_optional, parsed_time, stored_time};

pub struct AttemptWindow {
    pub count: i64,
    pub oldest: Option<NaiveDateTime>,
}

fn window_from_row(row: &Row) -> HouseholdResult<AttemptWindow> {
    let oldest: Option<String> = row.get(1)?;
    Ok(AttemptWindow {
        count: row.get(0)?,
        oldest: oldest.as_deref().map(parsed_time).transpose()?,
    })
}

pub async fn attempts_since(
    connection: &Connection,
    purpose: &str,
    subject: &str,
    since: NaiveDateTime,
) -> HouseholdResult<AttemptWindow> {
    Ok(fetch_optional(
        connection,
        "SELECT COUNT(*), MIN(attempted_at) FROM attempts WHERE purpose = ?1 AND subject = ?2 AND attempted_at > ?3",
        params![purpose, subject, stored_time(since)],
        window_from_row,
    )
    .await?
    .unwrap_or(AttemptWindow {
        count: 0,
        oldest: None,
    }))
}

pub async fn record_attempt(
    connection: &Connection,
    purpose: &str,
    subject: &str,
    at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO attempts (purpose, subject, attempted_at) VALUES (?1, ?2, ?3)",
            params![purpose, subject, stored_time(at)],
        )
        .await?;
    Ok(())
}

pub async fn forget_attempts(
    connection: &Connection,
    purpose: &str,
    subject: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM attempts WHERE purpose = ?1 AND subject = ?2",
            params![purpose, subject],
        )
        .await?;
    Ok(())
}

pub async fn forget_attempts_before(
    connection: &Connection,
    before: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM attempts WHERE attempted_at < ?1",
            params![stored_time(before)],
        )
        .await?;
    Ok(())
}
