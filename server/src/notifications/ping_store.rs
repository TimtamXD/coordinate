use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::Ping;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{
    count_of, fetch_all, fetch_optional, optional_time_column, stored_time, time_column,
};

const PING_COLUMNS: &str = "pings.id, pings.from_member_id, sender.name, pings.to_member_id, recipient.name, pings.message, pings.sent_at, pings.read_at FROM pings JOIN members AS sender ON sender.id = pings.from_member_id JOIN members AS recipient ON recipient.id = pings.to_member_id";

pub struct NewPing<'ping> {
    pub id: &'ping str,
    pub household_id: &'ping str,
    pub from_member_id: &'ping str,
    pub to_member_id: &'ping str,
    pub message: &'ping str,
    pub sent_at: NaiveDateTime,
}

fn ping_from_row(row: &Row) -> HouseholdResult<Ping> {
    Ok(Ping {
        id: row.get(0)?,
        from_member_id: row.get(1)?,
        from_name: row.get(2)?,
        to_member_id: row.get(3)?,
        to_name: row.get(4)?,
        message: row.get(5)?,
        sent_at: time_column(row, 6)?,
        read_at: optional_time_column(row, 7)?,
    })
}

pub async fn insert_ping(connection: &Connection, ping: NewPing<'_>) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO pings (id, household_id, from_member_id, to_member_id, message, sent_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![ping.id, ping.household_id, ping.from_member_id, ping.to_member_id, ping.message, stored_time(ping.sent_at)],
        )
        .await?;
    Ok(())
}

pub async fn ping_with_id(connection: &Connection, ping_id: &str) -> HouseholdResult<Option<Ping>> {
    fetch_optional(
        connection,
        &format!("SELECT {PING_COLUMNS} WHERE pings.id = ?1"),
        params![ping_id],
        ping_from_row,
    )
    .await
}

pub async fn unread_pings_for(
    connection: &Connection,
    member_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<Vec<Ping>> {
    fetch_all(
        connection,
        &format!("SELECT {PING_COLUMNS} WHERE pings.to_member_id = ?1 AND pings.read_at IS NULL AND pings.sent_at > ?2 ORDER BY pings.sent_at DESC, pings.rowid DESC"),
        params![member_id, stored_time(since)],
        ping_from_row,
    )
    .await
}

pub async fn pings_sent_by(
    connection: &Connection,
    member_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<Vec<Ping>> {
    fetch_all(
        connection,
        &format!("SELECT {PING_COLUMNS} WHERE pings.from_member_id = ?1 AND pings.sent_at > ?2 ORDER BY pings.sent_at DESC, pings.rowid DESC"),
        params![member_id, stored_time(since)],
        ping_from_row,
    )
    .await
}

pub async fn mark_ping_read(
    connection: &Connection,
    ping_id: &str,
    member_id: &str,
    now: NaiveDateTime,
) -> HouseholdResult<u64> {
    Ok(connection
        .execute(
            "UPDATE pings SET read_at = COALESCE(read_at, ?1) WHERE id = ?2 AND to_member_id = ?3",
            params![stored_time(now), ping_id, member_id],
        )
        .await?)
}

pub async fn pings_from_to_since(
    connection: &Connection,
    from_member_id: &str,
    to_member_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM pings WHERE from_member_id = ?1 AND to_member_id = ?2 AND sent_at > ?3",
        params![from_member_id, to_member_id, stored_time(since)],
    )
    .await
}

pub async fn pings_from_since(
    connection: &Connection,
    from_member_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM pings WHERE from_member_id = ?1 AND sent_at > ?2",
        params![from_member_id, stored_time(since)],
    )
    .await
}
