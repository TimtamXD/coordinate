use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::BackupStatus;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_optional, stored_time, time_column};

fn status_from_row(row: &Row) -> HouseholdResult<BackupStatus> {
    Ok(BackupStatus {
        last_backup_at: Some(time_column(row, 0)?),
        downloaded_by: row.get(1)?,
    })
}

pub async fn record_backup(
    connection: &Connection,
    household_id: &str,
    member_id: &str,
    downloaded_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO household_backups (household_id, downloaded_at, downloaded_by_member_id) VALUES (?1, ?2, ?3) ON CONFLICT(household_id) DO UPDATE SET downloaded_at = excluded.downloaded_at, downloaded_by_member_id = excluded.downloaded_by_member_id",
            params![household_id, stored_time(downloaded_at), member_id],
        )
        .await?;
    Ok(())
}

pub async fn backup_status(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<BackupStatus> {
    let status = fetch_optional(
        connection,
        "SELECT household_backups.downloaded_at, members.name FROM household_backups LEFT JOIN members ON members.id = household_backups.downloaded_by_member_id AND members.left_at IS NULL WHERE household_backups.household_id = ?1",
        params![household_id],
        status_from_row,
    )
    .await?;
    Ok(status.unwrap_or(BackupStatus {
        last_backup_at: None,
        downloaded_by: None,
    }))
}
