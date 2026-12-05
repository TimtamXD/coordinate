use chrono::{DateTime, NaiveDateTime, Utc};
use libsql::{Connection, Row, params};

use super::model::Reminder;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{count_of, fetch_all, fetch_optional, stored_time, time_column};

const REMINDER_COLUMNS: &str = "reminders.id, reminders.for_member_id, recipient.name, reminders.set_by_member_id, setter.name, reminders.message, reminders.due_at FROM reminders JOIN members AS recipient ON recipient.id = reminders.for_member_id JOIN members AS setter ON setter.id = reminders.set_by_member_id";
const WAITING: &str = "reminders.sent_at IS NULL AND reminders.cancelled_at IS NULL";

pub struct NewReminder<'reminder> {
    pub id: &'reminder str,
    pub household_id: &'reminder str,
    pub set_by_member_id: &'reminder str,
    pub for_member_id: &'reminder str,
    pub message: &'reminder str,
    pub due_at: DateTime<Utc>,
    pub created_at: NaiveDateTime,
}

fn reminder_from_row(row: &Row) -> HouseholdResult<Reminder> {
    Ok(Reminder {
        id: row.get(0)?,
        for_member_id: row.get(1)?,
        for_name: row.get(2)?,
        set_by_member_id: row.get(3)?,
        set_by_name: row.get(4)?,
        message: row.get(5)?,
        due_at: time_column(row, 6)?.and_utc(),
    })
}

fn utc_text(moment: DateTime<Utc>) -> String {
    stored_time(moment.naive_utc())
}

pub async fn insert_reminder(
    connection: &Connection,
    reminder: NewReminder<'_>,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO reminders (id, household_id, set_by_member_id, for_member_id, message, due_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![reminder.id, reminder.household_id, reminder.set_by_member_id, reminder.for_member_id, reminder.message, utc_text(reminder.due_at), stored_time(reminder.created_at)],
        )
        .await?;
    Ok(())
}

pub async fn reminder_with_id(
    connection: &Connection,
    reminder_id: &str,
    member_id: &str,
) -> HouseholdResult<Option<Reminder>> {
    fetch_optional(
        connection,
        &format!("SELECT {REMINDER_COLUMNS} WHERE reminders.id = ?1 AND (reminders.for_member_id = ?2 OR reminders.set_by_member_id = ?2)"),
        params![reminder_id, member_id],
        reminder_from_row,
    )
    .await
}

pub async fn upcoming_reminders_of(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<Vec<Reminder>> {
    fetch_all(
        connection,
        &format!("SELECT {REMINDER_COLUMNS} WHERE {WAITING} AND (reminders.for_member_id = ?1 OR reminders.set_by_member_id = ?1) ORDER BY reminders.due_at, reminders.rowid"),
        params![member_id],
        reminder_from_row,
    )
    .await
}

pub async fn waiting_reminders_set_by(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<i64> {
    count_of(
        connection,
        &format!(
            "SELECT COUNT(*) FROM reminders WHERE {WAITING} AND reminders.set_by_member_id = ?1"
        ),
        params![member_id],
    )
    .await
}

pub async fn set_cancelled(
    connection: &Connection,
    reminder_id: &str,
    cancelled_at: Option<NaiveDateTime>,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE reminders SET cancelled_at = ?1 WHERE id = ?2 AND sent_at IS NULL",
            params![cancelled_at.map(stored_time), reminder_id],
        )
        .await?;
    Ok(())
}

pub async fn due_reminders(
    connection: &Connection,
    now: DateTime<Utc>,
) -> HouseholdResult<Vec<Reminder>> {
    fetch_all(
        connection,
        &format!("SELECT {REMINDER_COLUMNS} WHERE {WAITING} AND reminders.due_at <= ?1 AND recipient.left_at IS NULL ORDER BY reminders.due_at"),
        params![utc_text(now)],
        reminder_from_row,
    )
    .await
}

pub async fn claim_reminder(
    connection: &Connection,
    reminder_id: &str,
    now: DateTime<Utc>,
) -> HouseholdResult<bool> {
    let claimed = connection
        .execute(
            "UPDATE reminders SET sent_at = ?1 WHERE id = ?2 AND sent_at IS NULL AND cancelled_at IS NULL",
            params![utc_text(now), reminder_id],
        )
        .await?;
    Ok(claimed == 1)
}

pub async fn claim_chore_reminder(
    connection: &Connection,
    chore_id: &str,
    starts_at: NaiveDateTime,
    member_id: &str,
    now: DateTime<Utc>,
) -> HouseholdResult<bool> {
    let claimed = connection
        .execute(
            "INSERT OR IGNORE INTO chore_reminders_sent (chore_id, starts_at, member_id, sent_at) VALUES (?1, ?2, ?3, ?4)",
            params![chore_id, stored_time(starts_at), member_id, utc_text(now)],
        )
        .await?;
    Ok(claimed == 1)
}

pub async fn forget_old_notifications(
    connection: &Connection,
    before: DateTime<Utc>,
    before_local: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM reminders WHERE (sent_at IS NOT NULL AND sent_at < ?1) OR (cancelled_at IS NOT NULL AND cancelled_at < ?2)",
            params![utc_text(before), stored_time(before_local)],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM chore_reminders_sent WHERE sent_at < ?1",
            params![utc_text(before)],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM pings WHERE sent_at < ?1",
            params![stored_time(before_local)],
        )
        .await?;
    Ok(())
}
