use rusqlite::{Connection, OptionalExtension, Row, params};

use super::model::Member;
use crate::platform::errors::HouseholdResult;

const MEMBER_COLUMNS: &str = "id, name, colour, key, calendar_token";

fn member_from_row(row: &Row<'_>) -> rusqlite::Result<Member> {
    Ok(Member {
        id: row.get(0)?,
        name: row.get(1)?,
        colour: row.get(2)?,
        key: row.get(3)?,
        calendar_token: row.get(4)?,
    })
}

pub fn home_name(connection: &Connection) -> HouseholdResult<Option<String>> {
    Ok(connection
        .query_row("SELECT name FROM home WHERE id = 1", [], |row| row.get(0))
        .optional()?)
}

pub fn save_home_name(connection: &Connection, name: &str) -> HouseholdResult<()> {
    connection.execute("INSERT INTO home (id, name) VALUES (1, ?1)", params![name])?;
    Ok(())
}

pub fn insert_member(
    connection: &Connection,
    member: &Member,
    joined_at: &str,
) -> HouseholdResult<()> {
    connection.execute(
        "INSERT INTO members (id, name, colour, key, calendar_token, joined_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![member.id, member.name, member.colour, member.key, member.calendar_token, joined_at],
    )?;
    Ok(())
}

pub fn replace_key(connection: &Connection, member_id: &str, key: &str) -> HouseholdResult<()> {
    connection.execute(
        "UPDATE members SET key = ?1 WHERE id = ?2",
        params![key, member_id],
    )?;
    Ok(())
}

pub fn all_members(connection: &Connection) -> HouseholdResult<Vec<Member>> {
    let mut query = connection.prepare(&format!(
        "SELECT {MEMBER_COLUMNS} FROM members ORDER BY joined_at, rowid"
    ))?;
    let members = query
        .query_map([], member_from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(members)
}

fn member_where(
    connection: &Connection,
    column: &str,
    value: &str,
) -> HouseholdResult<Option<Member>> {
    let statement = format!("SELECT {MEMBER_COLUMNS} FROM members WHERE {column} = ?1");
    Ok(connection
        .query_row(&statement, params![value], member_from_row)
        .optional()?)
}

pub fn member_by_id(connection: &Connection, id: &str) -> HouseholdResult<Option<Member>> {
    member_where(connection, "id", id)
}

pub fn member_by_key(connection: &Connection, key: &str) -> HouseholdResult<Option<Member>> {
    member_where(connection, "key", key)
}

pub fn member_by_calendar_token(
    connection: &Connection,
    token: &str,
) -> HouseholdResult<Option<Member>> {
    member_where(connection, "calendar_token", token)
}
