use chrono::{DateTime, NaiveDateTime, Utc};
use libsql::{Connection, Row, params};

use super::model::{InboxItem, InboxKind};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{
    fetch_all, fetch_optional, optional_time_column, parsed_time, stored_time, time_column,
};

fn item_from_row(kind: InboxKind, row: &Row) -> HouseholdResult<InboxItem> {
    Ok(InboxItem {
        kind,
        id: row.get(0)?,
        title: row.get(1)?,
        from_member_id: row.get(2)?,
        from_name: row.get(3)?,
        starts_at: optional_time_column(row, 4)?,
        at: time_column(row, 5)?.and_utc(),
        is_new: false,
    })
}

fn ping_item(row: &Row) -> HouseholdResult<InboxItem> {
    item_from_row(InboxKind::Ping, row)
}

fn reminder_item(row: &Row) -> HouseholdResult<InboxItem> {
    item_from_row(InboxKind::Reminder, row)
}

fn chore_item(row: &Row) -> HouseholdResult<InboxItem> {
    item_from_row(InboxKind::Chore, row)
}

pub async fn pings_in_inbox(
    connection: &Connection,
    member_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<Vec<InboxItem>> {
    fetch_all(
        connection,
        "SELECT pings.id, pings.message, pings.from_member_id, sender.name, NULL, pings.sent_at FROM pings JOIN members AS sender ON sender.id = pings.from_member_id WHERE pings.to_member_id = ?1 AND pings.sent_at > ?2",
        params![member_id, stored_time(since)],
        ping_item,
    )
    .await
}

pub async fn reminders_in_inbox(
    connection: &Connection,
    member_id: &str,
    since_utc: NaiveDateTime,
) -> HouseholdResult<Vec<InboxItem>> {
    fetch_all(
        connection,
        "SELECT reminders.id, reminders.message, reminders.set_by_member_id, setter.name, NULL, reminders.sent_at FROM reminders JOIN members AS setter ON setter.id = reminders.set_by_member_id WHERE reminders.for_member_id = ?1 AND reminders.sent_at IS NOT NULL AND reminders.cancelled_at IS NULL AND reminders.sent_at > ?2",
        params![member_id, stored_time(since_utc)],
        reminder_item,
    )
    .await
}

pub async fn chore_reminders_in_inbox(
    connection: &Connection,
    member_id: &str,
    since_utc: NaiveDateTime,
) -> HouseholdResult<Vec<InboxItem>> {
    fetch_all(
        connection,
        "SELECT sent.chore_id, json_extract(chores.body, '$.title'), NULL, NULL, sent.starts_at, sent.sent_at FROM chore_reminders_sent AS sent JOIN chores ON chores.id = sent.chore_id WHERE sent.member_id = ?1 AND sent.sent_at > ?2",
        params![member_id, stored_time(since_utc)],
        chore_item,
    )
    .await
}

pub async fn inbox_seen_at(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<Option<DateTime<Utc>>> {
    let seen: Option<String> = fetch_optional(
        connection,
        "SELECT seen_at FROM inbox_seen WHERE member_id = ?1",
        params![member_id],
        |row| Ok(row.get(0)?),
    )
    .await?;
    Ok(seen
        .as_deref()
        .map(parsed_time)
        .transpose()?
        .map(|moment| moment.and_utc()))
}

pub async fn mark_inbox_seen(
    connection: &Connection,
    member_id: &str,
    seen_up_to: DateTime<Utc>,
    pings_up_to: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO inbox_seen (member_id, seen_at) VALUES (?1, ?2) ON CONFLICT(member_id) DO UPDATE SET seen_at = MAX(seen_at, excluded.seen_at)",
            params![member_id, stored_time(seen_up_to.naive_utc())],
        )
        .await?;
    connection
        .execute(
            "UPDATE pings SET read_at = sent_at WHERE to_member_id = ?1 AND read_at IS NULL AND sent_at <= ?2",
            params![member_id, stored_time(pings_up_to)],
        )
        .await?;
    Ok(())
}
