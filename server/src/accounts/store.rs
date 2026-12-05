use libsql::{Connection, Row, params};

use super::model::{Account, NewAccountRow, StoredAccount};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::fetch_optional;

const ACCOUNT_COLUMNS: &str = "id, email, name, password_hash, recovery_hash";

fn account_from_row(row: &Row) -> HouseholdResult<StoredAccount> {
    Ok(StoredAccount {
        account: Account {
            id: row.get(0)?,
            email: row.get(1)?,
            name: row.get(2)?,
        },
        password_hash: row.get(3)?,
        recovery_hash: row.get(4)?,
    })
}

pub async fn insert_account(
    connection: &Connection,
    row: NewAccountRow<'_>,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO accounts (id, email, name, password_hash, recovery_hash, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![row.id, row.email, row.name, row.password_hash, row.recovery_hash, row.created_at],
        )
        .await?;
    Ok(())
}

pub async fn account_with_email(
    connection: &Connection,
    email: &str,
) -> HouseholdResult<Option<StoredAccount>> {
    let statement = format!("SELECT {ACCOUNT_COLUMNS} FROM accounts WHERE email = ?1");
    fetch_optional(connection, &statement, params![email], account_from_row).await
}

pub async fn account_with_id(
    connection: &Connection,
    id: &str,
) -> HouseholdResult<Option<StoredAccount>> {
    let statement = format!("SELECT {ACCOUNT_COLUMNS} FROM accounts WHERE id = ?1");
    fetch_optional(connection, &statement, params![id], account_from_row).await
}

pub async fn replace_password(
    connection: &Connection,
    account_id: &str,
    password_hash: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE accounts SET password_hash = ?1 WHERE id = ?2",
            params![password_hash, account_id],
        )
        .await?;
    Ok(())
}

pub async fn replace_recovery(
    connection: &Connection,
    account_id: &str,
    recovery_hash: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE accounts SET recovery_hash = ?1 WHERE id = ?2",
            params![recovery_hash, account_id],
        )
        .await?;
    Ok(())
}

pub async fn delete_account(connection: &Connection, account_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM sessions WHERE account_id = ?1",
            params![account_id],
        )
        .await?;
    connection
        .execute("DELETE FROM accounts WHERE id = ?1", params![account_id])
        .await?;
    Ok(())
}
