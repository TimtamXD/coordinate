use rusqlite::{Connection, OptionalExtension, params};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::errors::HouseholdResult;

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

pub fn save_body(
    connection: &Connection,
    kind: RecordKind,
    id: &str,
    body: &str,
) -> HouseholdResult<()> {
    let statement = format!(
        "INSERT INTO {} (id, body) VALUES (?1, ?2) ON CONFLICT(id) DO UPDATE SET body = excluded.body",
        kind.table()
    );
    connection.execute(&statement, params![id, body])?;
    Ok(())
}

pub fn load_body(
    connection: &Connection,
    kind: RecordKind,
    id: &str,
) -> HouseholdResult<Option<String>> {
    let statement = format!("SELECT body FROM {} WHERE id = ?1", kind.table());
    Ok(connection
        .query_row(&statement, params![id], |row| row.get(0))
        .optional()?)
}

pub fn delete_body(connection: &Connection, kind: RecordKind, id: &str) -> HouseholdResult<()> {
    let statement = format!("DELETE FROM {} WHERE id = ?1", kind.table());
    connection.execute(&statement, params![id])?;
    Ok(())
}

pub fn save<T: Serialize>(
    connection: &Connection,
    kind: RecordKind,
    id: &str,
    record: &T,
) -> HouseholdResult<()> {
    save_body(connection, kind, id, &serde_json::to_string(record)?)
}

pub fn load<T: DeserializeOwned>(
    connection: &Connection,
    kind: RecordKind,
    id: &str,
) -> HouseholdResult<Option<T>> {
    match load_body(connection, kind, id)? {
        Some(body) => Ok(Some(serde_json::from_str(&body)?)),
        None => Ok(None),
    }
}

pub fn load_all<T: DeserializeOwned>(
    connection: &Connection,
    kind: RecordKind,
) -> HouseholdResult<Vec<T>> {
    let statement = format!("SELECT body FROM {} ORDER BY rowid", kind.table());
    let mut query = connection.prepare(&statement)?;
    let bodies = query
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    bodies
        .iter()
        .map(|body| Ok(serde_json::from_str(body)?))
        .collect()
}
