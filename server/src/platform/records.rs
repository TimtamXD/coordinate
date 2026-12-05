use libsql::{Connection, Row, params};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::errors::HouseholdResult;
use super::rows::{fetch_all, fetch_optional};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Chore,
    Item,
    ShoppingEntry,
}

impl RecordKind {
    fn table(self) -> &'static str {
        match self {
            RecordKind::Chore => "chores",
            RecordKind::Item => "items",
            RecordKind::ShoppingEntry => "shopping",
        }
    }
}

pub async fn save_body(
    connection: &Connection,
    household_id: &str,
    kind: RecordKind,
    id: &str,
    body: &str,
) -> HouseholdResult<()> {
    let statement = format!(
        "INSERT INTO {table} (id, household_id, body) VALUES (?1, ?2, ?3) ON CONFLICT(id) DO UPDATE SET body = excluded.body WHERE {table}.household_id = excluded.household_id",
        table = kind.table()
    );
    connection
        .execute(&statement, params![id, household_id, body])
        .await?;
    Ok(())
}

fn body_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

pub async fn load_body(
    connection: &Connection,
    household_id: &str,
    kind: RecordKind,
    id: &str,
) -> HouseholdResult<Option<String>> {
    let statement = format!(
        "SELECT body FROM {} WHERE id = ?1 AND household_id = ?2",
        kind.table()
    );
    fetch_optional(
        connection,
        &statement,
        params![id, household_id],
        body_from_row,
    )
    .await
}

pub async fn delete_body(
    connection: &Connection,
    household_id: &str,
    kind: RecordKind,
    id: &str,
) -> HouseholdResult<()> {
    let statement = format!(
        "DELETE FROM {} WHERE id = ?1 AND household_id = ?2",
        kind.table()
    );
    connection
        .execute(&statement, params![id, household_id])
        .await?;
    Ok(())
}

pub async fn save<T: Serialize>(
    connection: &Connection,
    household_id: &str,
    kind: RecordKind,
    id: &str,
    record: &T,
) -> HouseholdResult<()> {
    save_body(
        connection,
        household_id,
        kind,
        id,
        &serde_json::to_string(record)?,
    )
    .await
}

pub async fn load<T: DeserializeOwned>(
    connection: &Connection,
    household_id: &str,
    kind: RecordKind,
    id: &str,
) -> HouseholdResult<Option<T>> {
    match load_body(connection, household_id, kind, id).await? {
        Some(body) => Ok(Some(serde_json::from_str(&body)?)),
        None => Ok(None),
    }
}

pub async fn load_all<T: DeserializeOwned>(
    connection: &Connection,
    household_id: &str,
    kind: RecordKind,
) -> HouseholdResult<Vec<T>> {
    let statement = format!(
        "SELECT body FROM {} WHERE household_id = ?1 ORDER BY rowid",
        kind.table()
    );
    let bodies = fetch_all(connection, &statement, params![household_id], body_from_row).await?;
    bodies
        .iter()
        .map(|body| Ok(serde_json::from_str(body)?))
        .collect()
}

pub async fn load_everywhere<T: DeserializeOwned>(
    connection: &Connection,
    kind: RecordKind,
) -> HouseholdResult<Vec<T>> {
    let statement = format!("SELECT body FROM {} ORDER BY rowid", kind.table());
    let bodies = fetch_all(connection, &statement, (), body_from_row).await?;
    bodies
        .iter()
        .map(|body| Ok(serde_json::from_str(body)?))
        .collect()
}
