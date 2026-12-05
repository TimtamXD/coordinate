use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{AppConnection, ConnectedApp, SignInCode, StoredApp};
use super::rules::returns_to;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_all, fetch_optional, stored_time, time_column};

pub struct NewConnection<'row> {
    pub id: &'row str,
    pub app_id: &'row str,
    pub member_id: &'row str,
    pub access_hash: &'row str,
    pub access_expires_at: NaiveDateTime,
    pub refresh_hash: &'row str,
    pub refresh_expires_at: NaiveDateTime,
    pub now: NaiveDateTime,
}

pub struct FreshTokens<'row> {
    pub access_hash: &'row str,
    pub access_expires_at: NaiveDateTime,
    pub refresh_hash: &'row str,
    pub refresh_expires_at: NaiveDateTime,
}

fn app_from_row(row: &Row) -> HouseholdResult<StoredApp> {
    let addresses: String = row.get(2)?;
    Ok(StoredApp {
        id: row.get(0)?,
        name: row.get(1)?,
        return_addresses: serde_json::from_str(&addresses)?,
    })
}

fn code_from_row(row: &Row) -> HouseholdResult<SignInCode> {
    Ok(SignInCode {
        client_id: row.get(0)?,
        member_id: row.get(1)?,
        return_address: row.get(2)?,
        challenge: row.get(3)?,
        expires_at: time_column(row, 4)?,
    })
}

fn connection_from_row(row: &Row) -> HouseholdResult<AppConnection> {
    Ok(AppConnection {
        id: row.get(0)?,
        client_id: row.get(1)?,
        member_id: row.get(2)?,
    })
}

fn connected_app_from_row(row: &Row) -> HouseholdResult<ConnectedApp> {
    let addresses: String = row.get(2)?;
    let first_address = serde_json::from_str::<Vec<String>>(&addresses)?
        .into_iter()
        .next()
        .unwrap_or_default();
    Ok(ConnectedApp {
        id: row.get(0)?,
        name: row.get(1)?,
        returns_to: returns_to(&first_address),
        connected_at: row.get(3)?,
        last_used_at: row.get(4)?,
    })
}

pub async fn save_app(connection: &Connection, app: &StoredApp, now: NaiveDateTime) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO oauth_apps (id, name, return_addresses, registered_at) VALUES (?1, ?2, ?3, ?4)",
            params![app.id.as_str(), app.name.as_str(), serde_json::to_string(&app.return_addresses)?, stored_time(now)],
        )
        .await?;
    Ok(())
}

pub async fn app_with_id(connection: &Connection, app_id: &str) -> HouseholdResult<Option<StoredApp>> {
    fetch_optional(
        connection,
        "SELECT id, name, return_addresses FROM oauth_apps WHERE id = ?1",
        params![app_id],
        app_from_row,
    )
    .await
}

pub async fn save_sign_in_code(connection: &Connection, code_hash: &str, code: &SignInCode) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO oauth_sign_in_codes (code_hash, app_id, member_id, return_address, challenge, expires_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![code_hash, code.client_id.as_str(), code.member_id.as_str(), code.return_address.as_str(), code.challenge.as_str(), stored_time(code.expires_at)],
        )
        .await?;
    Ok(())
}

pub async fn take_sign_in_code(connection: &Connection, code_hash: &str) -> HouseholdResult<Option<SignInCode>> {
    let code = fetch_optional(
        connection,
        "SELECT app_id, member_id, return_address, challenge, expires_at FROM oauth_sign_in_codes WHERE code_hash = ?1",
        params![code_hash],
        code_from_row,
    )
    .await?;
    connection
        .execute("DELETE FROM oauth_sign_in_codes WHERE code_hash = ?1", params![code_hash])
        .await?;
    Ok(code)
}

pub async fn save_connection(connection: &Connection, row: NewConnection<'_>) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO oauth_connections (id, app_id, member_id, access_hash, access_expires_at, refresh_hash, refresh_expires_at, connected_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![row.id, row.app_id, row.member_id, row.access_hash, stored_time(row.access_expires_at), row.refresh_hash, stored_time(row.refresh_expires_at), stored_time(row.now)],
        )
        .await?;
    Ok(())
}

const CONNECTION_COLUMNS: &str = "id, app_id, member_id";

pub async fn connection_with_access(connection: &Connection, access_hash: &str, now: NaiveDateTime) -> HouseholdResult<Option<AppConnection>> {
    let statement = format!("SELECT {CONNECTION_COLUMNS} FROM oauth_connections WHERE access_hash = ?1 AND access_expires_at > ?2");
    fetch_optional(connection, &statement, params![access_hash, stored_time(now)], connection_from_row).await
}

pub async fn connection_with_refresh(connection: &Connection, refresh_hash: &str, now: NaiveDateTime) -> HouseholdResult<Option<AppConnection>> {
    let statement = format!("SELECT {CONNECTION_COLUMNS} FROM oauth_connections WHERE refresh_hash = ?1 AND refresh_expires_at > ?2");
    fetch_optional(connection, &statement, params![refresh_hash, stored_time(now)], connection_from_row).await
}

fn text_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

pub async fn connection_that_used(connection: &Connection, refresh_hash: &str) -> HouseholdResult<Option<String>> {
    fetch_optional(
        connection,
        "SELECT connection_id FROM oauth_used_refresh_tokens WHERE refresh_hash = ?1",
        params![refresh_hash],
        text_from_row,
    )
    .await
}

pub async fn replace_tokens(connection: &Connection, connection_id: &str, old_refresh_hash: &str, fresh: FreshTokens<'_>) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO oauth_used_refresh_tokens (refresh_hash, connection_id) VALUES (?1, ?2)",
            params![old_refresh_hash, connection_id],
        )
        .await?;
    connection
        .execute(
            "UPDATE oauth_connections SET access_hash = ?2, access_expires_at = ?3, refresh_hash = ?4, refresh_expires_at = ?5 WHERE id = ?1",
            params![connection_id, fresh.access_hash, stored_time(fresh.access_expires_at), fresh.refresh_hash, stored_time(fresh.refresh_expires_at)],
        )
        .await?;
    Ok(())
}

pub async fn note_connection_used(connection: &Connection, connection_id: &str, now: NaiveDateTime) -> HouseholdResult<()> {
    connection
        .execute("UPDATE oauth_connections SET last_used_at = ?2 WHERE id = ?1", params![connection_id, stored_time(now)])
        .await?;
    Ok(())
}

pub async fn connected_apps_of(connection: &Connection, member_id: &str) -> HouseholdResult<Vec<ConnectedApp>> {
    fetch_all(
        connection,
        "SELECT oauth_connections.id, oauth_apps.name, oauth_apps.return_addresses, oauth_connections.connected_at, oauth_connections.last_used_at FROM oauth_connections JOIN oauth_apps ON oauth_apps.id = oauth_connections.app_id WHERE oauth_connections.member_id = ?1 ORDER BY oauth_connections.connected_at",
        params![member_id],
        connected_app_from_row,
    )
    .await
}

pub async fn forget_connection(connection: &Connection, member_id: &str, connection_id: &str) -> HouseholdResult<u64> {
    connection
        .execute("DELETE FROM oauth_used_refresh_tokens WHERE connection_id = ?1", params![connection_id])
        .await?;
    Ok(connection
        .execute("DELETE FROM oauth_connections WHERE id = ?1 AND member_id = ?2", params![connection_id, member_id])
        .await?)
}

pub async fn forget_connections_of_account(connection: &Connection, account_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM oauth_connections WHERE member_id IN (SELECT id FROM members WHERE account_id = ?1)",
            params![account_id],
        )
        .await?;
    Ok(())
}

pub async fn forget_stolen_connection(connection: &Connection, connection_id: &str) -> HouseholdResult<()> {
    connection
        .execute("DELETE FROM oauth_connections WHERE id = ?1", params![connection_id])
        .await?;
    Ok(())
}
