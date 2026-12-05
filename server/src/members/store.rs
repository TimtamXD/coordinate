use libsql::{Connection, Row, params};

use super::model::Member;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_all, fetch_optional};

const MEMBER_COLUMNS: &str = "id, name, colour, key, calendar_token";

fn member_from_row(row: &Row) -> HouseholdResult<Member> {
    Ok(Member {
        id: row.get(0)?,
        name: row.get(1)?,
        colour: row.get(2)?,
        key: row.get(3)?,
        calendar_token: row.get(4)?,
    })
}

fn text_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

pub async fn home_name(connection: &Connection) -> HouseholdResult<Option<String>> {
    fetch_optional(
        connection,
        "SELECT name FROM home WHERE id = 1",
        (),
        text_from_row,
    )
    .await
}

pub async fn save_home_name(connection: &Connection, name: &str) -> HouseholdResult<()> {
    connection
        .execute("INSERT INTO home (id, name) VALUES (1, ?1)", params![name])
        .await?;
    Ok(())
}

pub async fn insert_member(
    connection: &Connection,
    member: &Member,
    joined_at: &str,
) -> HouseholdResult<()> {
    connection.execute(
        "INSERT INTO members (id, name, colour, key, calendar_token, joined_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![member.id.as_str(), member.name.as_str(), member.colour.as_str(), member.key.as_str(), member.calendar_token.as_str(), joined_at],
    ).await?;
    Ok(())
}

pub async fn replace_key(
    connection: &Connection,
    member_id: &str,
    key: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE members SET key = ?1 WHERE id = ?2",
            params![key, member_id],
        )
        .await?;
    Ok(())
}

pub async fn all_members(connection: &Connection) -> HouseholdResult<Vec<Member>> {
    let statement = format!("SELECT {MEMBER_COLUMNS} FROM members ORDER BY joined_at, rowid");
    fetch_all(connection, &statement, (), member_from_row).await
}

async fn member_where(
    connection: &Connection,
    column: &str,
    value: &str,
) -> HouseholdResult<Option<Member>> {
    let statement = format!("SELECT {MEMBER_COLUMNS} FROM members WHERE {column} = ?1");
    fetch_optional(connection, &statement, params![value], member_from_row).await
}

pub async fn member_by_id(connection: &Connection, id: &str) -> HouseholdResult<Option<Member>> {
    member_where(connection, "id", id).await
}

pub async fn member_by_key(connection: &Connection, key: &str) -> HouseholdResult<Option<Member>> {
    member_where(connection, "key", key).await
}

pub async fn member_by_calendar_token(
    connection: &Connection,
    token: &str,
) -> HouseholdResult<Option<Member>> {
    member_where(connection, "calendar_token", token).await
}

pub async fn agent_for_key(connection: &Connection, key: &str) -> HouseholdResult<Option<String>> {
    fetch_optional(
        connection,
        "SELECT agent FROM agent_names WHERE key = ?1",
        params![key],
        text_from_row,
    )
    .await
}

pub async fn remember_agent(
    connection: &Connection,
    key: &str,
    agent: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_names (key, agent) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET agent = excluded.agent",
            params![key, agent],
        )
        .await?;
    Ok(())
}
