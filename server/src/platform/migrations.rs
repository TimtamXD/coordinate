use libsql::{Connection, Row, params};

use super::errors::HouseholdResult;
use super::ids::new_id;
use super::rows::{fetch_all, fetch_optional};
use super::secrets::fingerprint;

const SCHEMA_BEFORE_ACCOUNTS: &str = include_str!("schema.sql");
const ACCOUNTS_SCHEMA: &str = include_str!("schema_accounts.sql");
const EVENT_LOG_SCHEMA: &str = include_str!("schema_event_log.sql");
const OAUTH_SCHEMA: &str = include_str!("schema_oauth.sql");
const NOTIFICATIONS_SCHEMA: &str = include_str!("schema_notifications.sql");
const INVITES_SCHEMA: &str = include_str!("schema_invites.sql");
const AVATARS_SCHEMA: &str = include_str!("schema_avatars.sql");
const AGENTS_SCHEMA: &str = include_str!("schema_agents.sql");
const GAMES_SCHEMA: &str = include_str!("schema_games.sql");
const BILLING_SCHEMA: &str = include_str!("schema_billing.sql");
const BACKUPS_SCHEMA: &str = include_str!("schema_backups.sql");
const VERSION_WITH_ACCOUNTS: i64 = 2;
const BEGIN_WITHOUT_CHECKING_LINKS: &str = "PRAGMA foreign_keys = OFF; BEGIN;";
const COMMIT_AND_CHECK_LINKS: &str = "COMMIT; PRAGMA foreign_keys = ON;";
const ROLL_BACK_AND_CHECK_LINKS: &str = "ROLLBACK; PRAGMA foreign_keys = ON;";
const DATA_TABLES: [&str; 5] = ["chores", "items", "shopping", "notes", "activity"];

struct MemberBeforeAccounts {
    id: String,
    name: String,
    colour: String,
    key: String,
    joined_at: String,
    agent_name: Option<String>,
}

fn version_from_row(row: &Row) -> HouseholdResult<Option<i64>> {
    Ok(row.get(0)?)
}

fn text_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

fn member_from_row(row: &Row) -> HouseholdResult<MemberBeforeAccounts> {
    Ok(MemberBeforeAccounts {
        id: row.get(0)?,
        name: row.get(1)?,
        colour: row.get(2)?,
        key: row.get(3)?,
        joined_at: row.get(4)?,
        agent_name: row.get(5)?,
    })
}

async fn schema_version(connection: &Connection) -> HouseholdResult<i64> {
    let version = fetch_optional(
        connection,
        "SELECT MAX(version) FROM schema_version",
        (),
        version_from_row,
    )
    .await?;
    Ok(version.flatten().unwrap_or(1))
}

pub async fn bring_up_to_date(connection: &Connection, now: &str) -> HouseholdResult<()> {
    bring_accounts_up_to_date(connection, now).await?;
    connection.execute_batch(&later_tables()).await?;
    Ok(())
}

fn later_tables() -> String {
    [
        EVENT_LOG_SCHEMA,
        OAUTH_SCHEMA,
        NOTIFICATIONS_SCHEMA,
        INVITES_SCHEMA,
        AGENTS_SCHEMA,
        AVATARS_SCHEMA,
        GAMES_SCHEMA,
        BILLING_SCHEMA,
        BACKUPS_SCHEMA,
    ]
    .join("\n")
}

async fn bring_accounts_up_to_date(connection: &Connection, now: &str) -> HouseholdResult<()> {
    connection
        .execute_batch("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)")
        .await?;
    if schema_version(connection).await? >= VERSION_WITH_ACCOUNTS {
        return Ok(());
    }
    connection.execute_batch(SCHEMA_BEFORE_ACCOUNTS).await?;
    match add_accounts(connection, now).await {
        Err(_) if schema_version(connection).await? >= VERSION_WITH_ACCOUNTS => Ok(()),
        outcome => outcome,
    }
}

async fn add_accounts(connection: &Connection, now: &str) -> HouseholdResult<()> {
    connection
        .execute_batch(BEGIN_WITHOUT_CHECKING_LINKS)
        .await?;
    match move_everyone_onto_accounts(connection, now).await {
        Ok(()) => {
            connection.execute_batch(COMMIT_AND_CHECK_LINKS).await?;
            Ok(())
        }
        Err(problem) => {
            connection.execute_batch(ROLL_BACK_AND_CHECK_LINKS).await?;
            Err(problem)
        }
    }
}

async fn move_everyone_onto_accounts(connection: &Connection, now: &str) -> HouseholdResult<()> {
    connection.execute_batch(ACCOUNTS_SCHEMA).await?;
    let home_name = fetch_optional(
        connection,
        "SELECT name FROM home WHERE id = 1",
        (),
        text_from_row,
    )
    .await?;
    if let Some(home_name) = home_name {
        move_home_into_a_household(connection, &home_name, now).await?;
    }
    connection
        .execute_batch(
            "DROP TABLE agent_names; DROP TABLE members; DROP TABLE home; ALTER TABLE members_with_accounts RENAME TO members;",
        )
        .await?;
    connection
        .execute(
            "INSERT INTO schema_version (version) VALUES (?1)",
            params![VERSION_WITH_ACCOUNTS],
        )
        .await?;
    Ok(())
}

async fn move_home_into_a_household(
    connection: &Connection,
    home_name: &str,
    now: &str,
) -> HouseholdResult<()> {
    let household_id = new_id();
    connection
        .execute(
            "INSERT INTO households (id, name, is_from_before_accounts, created_at) VALUES (?1, ?2, 1, ?3)",
            params![household_id.as_str(), home_name, now],
        )
        .await?;
    let members = fetch_all(
        connection,
        "SELECT members.id, members.name, members.colour, members.key, members.joined_at, agent_names.agent FROM members LEFT JOIN agent_names ON agent_names.key = members.key ORDER BY members.rowid",
        (),
        member_from_row,
    )
    .await?;
    for member in members {
        connection
            .execute(
                "INSERT INTO members_with_accounts (id, household_id, name, colour, role, key_hash, agent_name, joined_at) VALUES (?1, ?2, ?3, ?4, 'member', ?5, ?6, ?7)",
                params![member.id, household_id.as_str(), member.name, member.colour, fingerprint(&member.key), member.agent_name, member.joined_at],
            )
            .await?;
    }
    for table in DATA_TABLES {
        connection
            .execute(
                &format!("UPDATE {table} SET household_id = ?1"),
                params![household_id.as_str()],
            )
            .await?;
    }
    Ok(())
}
