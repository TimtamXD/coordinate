use chrono::NaiveDateTime;
use libsql::{Connection, Row, params::IntoParams};

use super::errors::{HouseholdError, HouseholdResult};

const STORED_TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S%.f";
const STORED_TIME_FORMATS: [&str; 3] =
    [STORED_TIME_FORMAT, "%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%d %H:%M"];

pub async fn fetch_all<T>(
    connection: &Connection,
    statement: &str,
    values: impl IntoParams,
    read: fn(&Row) -> HouseholdResult<T>,
) -> HouseholdResult<Vec<T>> {
    let mut rows = connection.query(statement, values).await?;
    let mut records = Vec::new();
    while let Some(row) = rows.next().await? {
        records.push(read(&row)?);
    }
    Ok(records)
}

pub async fn fetch_optional<T>(
    connection: &Connection,
    statement: &str,
    values: impl IntoParams,
    read: fn(&Row) -> HouseholdResult<T>,
) -> HouseholdResult<Option<T>> {
    let mut rows = connection.query(statement, values).await?;
    match rows.next().await? {
        Some(row) => Ok(Some(read(&row)?)),
        None => Ok(None),
    }
}

pub fn stored_time(moment: NaiveDateTime) -> String {
    moment.format(STORED_TIME_FORMAT).to_string()
}

pub fn parsed_time(text: &str) -> HouseholdResult<NaiveDateTime> {
    STORED_TIME_FORMATS
        .iter()
        .find_map(|format| NaiveDateTime::parse_from_str(text, format).ok())
        .ok_or_else(|| HouseholdError::Corrupt(format!("unreadable time {text}")))
}

pub fn time_column(row: &Row, column: i32) -> HouseholdResult<NaiveDateTime> {
    let text: String = row.get(column)?;
    parsed_time(&text)
}

pub fn optional_time_column(row: &Row, column: i32) -> HouseholdResult<Option<NaiveDateTime>> {
    let text: Option<String> = row.get(column)?;
    match text {
        Some(_) => time_column(row, column).map(Some),
        None => Ok(None),
    }
}

fn count_from_row(row: &Row) -> HouseholdResult<i64> {
    Ok(row.get(0)?)
}

pub async fn count_of(
    connection: &Connection,
    statement: &str,
    values: impl IntoParams,
) -> HouseholdResult<i64> {
    fetch_optional(connection, statement, values, count_from_row)
        .await?
        .ok_or_else(|| HouseholdError::Corrupt("count returned no row".into()))
}
