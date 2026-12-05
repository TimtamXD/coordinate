use libsql::{Connection, Row, params};

use super::model::{HouseholdRow, HouseholdSummary};
use crate::members::model::Role;
use crate::notifications::device_store::forget_household_notifications;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_all, fetch_optional};

const HOUSEHOLD_DATA_TABLES: [&str; 12] = [
    "chores",
    "items",
    "shopping",
    "notes",
    "activity",
    "event_log",
    "household_invites",
    "team_goals",
    "team_goal_weeks",
    "stickers_earned",
    "household_plans",
    "household_backups",
];

fn household_from_row(row: &Row) -> HouseholdResult<HouseholdRow> {
    Ok(HouseholdRow {
        id: row.get(0)?,
        name: row.get(1)?,
    })
}

fn summary_from_row(row: &Row) -> HouseholdResult<HouseholdSummary> {
    let role: String = row.get(2)?;
    Ok(HouseholdSummary {
        id: row.get(0)?,
        name: row.get(1)?,
        role: if role == "owner" {
            Role::Owner
        } else {
            Role::Member
        },
    })
}

pub struct JoinCodeRow<'row> {
    pub code_hash: &'row str,
    pub expires_at: &'row str,
}

pub async fn insert_household(
    connection: &Connection,
    household: &HouseholdRow,
    code: JoinCodeRow<'_>,
    created_at: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO households (id, name, join_code_hash, join_code_expires_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![household.id.as_str(), household.name.as_str(), code.code_hash, code.expires_at, created_at],
        )
        .await?;
    Ok(())
}

pub async fn households_for_account(
    connection: &Connection,
    account_id: &str,
) -> HouseholdResult<Vec<HouseholdSummary>> {
    fetch_all(
        connection,
        "SELECT households.id, households.name, members.role FROM members JOIN households ON households.id = members.household_id WHERE members.account_id = ?1 AND members.left_at IS NULL ORDER BY members.joined_at, members.rowid",
        params![account_id],
        summary_from_row,
    )
    .await
}

pub async fn household_with_code(
    connection: &Connection,
    code_hash: &str,
    now: &str,
) -> HouseholdResult<Option<HouseholdRow>> {
    fetch_optional(
        connection,
        "SELECT id, name FROM households WHERE join_code_hash = ?1 AND join_code_expires_at > ?2",
        params![code_hash, now],
        household_from_row,
    )
    .await
}

pub async fn household_with_id(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Option<HouseholdRow>> {
    fetch_optional(
        connection,
        "SELECT id, name FROM households WHERE id = ?1",
        params![household_id],
        household_from_row,
    )
    .await
}

pub async fn household_from_before_accounts(
    connection: &Connection,
) -> HouseholdResult<Option<HouseholdRow>> {
    fetch_optional(
        connection,
        "SELECT id, name FROM households WHERE is_from_before_accounts = 1 LIMIT 1",
        (),
        household_from_row,
    )
    .await
}

pub async fn replace_join_code(
    connection: &Connection,
    household_id: &str,
    code: JoinCodeRow<'_>,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE households SET join_code_hash = ?1, join_code_expires_at = ?2, is_from_before_accounts = 0 WHERE id = ?3",
            params![code.code_hash, code.expires_at, household_id],
        )
        .await?;
    Ok(())
}

pub async fn rename_household(
    connection: &Connection,
    household_id: &str,
    name: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE households SET name = ?1 WHERE id = ?2",
            params![name, household_id],
        )
        .await?;
    Ok(())
}

pub async fn delete_household(connection: &Connection, household_id: &str) -> HouseholdResult<()> {
    for table in HOUSEHOLD_DATA_TABLES {
        connection
            .execute(
                &format!("DELETE FROM {table} WHERE household_id = ?1"),
                params![household_id],
            )
            .await?;
    }
    forget_household_notifications(connection, household_id).await?;
    connection
        .execute(
            "DELETE FROM feedback WHERE member_id IN (SELECT id FROM members WHERE household_id = ?1)",
            params![household_id],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM members WHERE household_id = ?1",
            params![household_id],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM households WHERE id = ?1",
            params![household_id],
        )
        .await?;
    Ok(())
}
