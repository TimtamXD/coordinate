use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::known_apps::app_name;
use super::model::{SignInCode, StoredApp};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_optional, stored_time, time_column};

fn app_from_row(row: &Row) -> HouseholdResult<StoredApp> {
    let addresses: String = row.get(2)?;
    let return_addresses: Vec<String> = serde_json::from_str(&addresses)?;
    Ok(StoredApp {
        id: row.get(0)?,
        name: app_name(row.get(1)?, &return_addresses),
        return_addresses,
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

pub async fn save_app(
    connection: &Connection,
    app: &StoredApp,
    now: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO oauth_apps (id, name, return_addresses, registered_at) VALUES (?1, ?2, ?3, ?4)",
            params![app.id.as_str(), app.name.as_str(), serde_json::to_string(&app.return_addresses)?, stored_time(now)],
        )
        .await?;
    Ok(())
}

pub async fn app_with_id(
    connection: &Connection,
    app_id: &str,
) -> HouseholdResult<Option<StoredApp>> {
    fetch_optional(
        connection,
        "SELECT id, name, return_addresses FROM oauth_apps WHERE id = ?1",
        params![app_id],
        app_from_row,
    )
    .await
}

pub async fn save_sign_in_code(
    connection: &Connection,
    code_hash: &str,
    code: &SignInCode,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO oauth_sign_in_codes (code_hash, app_id, member_id, return_address, challenge, expires_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![code_hash, code.client_id.as_str(), code.member_id.as_str(), code.return_address.as_str(), code.challenge.as_str(), stored_time(code.expires_at)],
        )
        .await?;
    Ok(())
}

pub async fn take_sign_in_code(
    connection: &Connection,
    code_hash: &str,
    now: NaiveDateTime,
) -> HouseholdResult<Option<SignInCode>> {
    connection
        .execute(
            "DELETE FROM oauth_sign_in_codes WHERE expires_at <= ?1",
            params![stored_time(now)],
        )
        .await?;
    let code = fetch_optional(
        connection,
        "SELECT app_id, member_id, return_address, challenge, expires_at FROM oauth_sign_in_codes WHERE code_hash = ?1",
        params![code_hash],
        code_from_row,
    )
    .await?;
    connection
        .execute(
            "DELETE FROM oauth_sign_in_codes WHERE code_hash = ?1",
            params![code_hash],
        )
        .await?;
    Ok(code)
}
