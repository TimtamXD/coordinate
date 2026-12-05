use libsql::{Connection, Row, params};

use super::model::{AgentSighting, Nickname};
use crate::oauth::known_apps::app_name;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::fetch_all;

fn key_agent_from_row(row: &Row) -> HouseholdResult<AgentSighting> {
    Ok(AgentSighting {
        member_id: row.get(0)?,
        person: row.get(1)?,
        given_name: row.get(2)?,
        connection_id: None,
        last_used_at: None,
    })
}

fn app_agent_from_row(row: &Row) -> HouseholdResult<AgentSighting> {
    let addresses: String = row.get(4)?;
    let return_addresses: Vec<String> = serde_json::from_str(&addresses)?;
    Ok(AgentSighting {
        member_id: row.get(0)?,
        person: row.get(1)?,
        connection_id: Some(row.get(2)?),
        given_name: app_name(row.get(3)?, &return_addresses),
        last_used_at: row.get(5)?,
    })
}

fn nickname_from_row(row: &Row) -> HouseholdResult<Nickname> {
    Ok(Nickname {
        member_id: row.get(0)?,
        agent_name: row.get(1)?,
        nickname: row.get(2)?,
    })
}

pub async fn agents_seen_in(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<AgentSighting>> {
    let mut sightings = fetch_all(
        connection,
        "SELECT members.id, members.name, members.agent_name FROM members WHERE members.household_id = ?1 AND members.agent_name IS NOT NULL AND members.left_at IS NULL ORDER BY members.rowid",
        params![household_id],
        key_agent_from_row,
    )
    .await?;
    sightings.extend(
        fetch_all(
            connection,
            "SELECT members.id, members.name, oauth_connections.id, oauth_apps.name, oauth_apps.return_addresses, oauth_connections.last_used_at FROM oauth_connections JOIN oauth_apps ON oauth_apps.id = oauth_connections.app_id JOIN members ON members.id = oauth_connections.member_id WHERE members.household_id = ?1 AND members.left_at IS NULL ORDER BY oauth_connections.connected_at",
            params![household_id],
            app_agent_from_row,
        )
        .await?,
    );
    Ok(sightings)
}

pub async fn nicknames_in(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<Nickname>> {
    fetch_all(
        connection,
        "SELECT agent_nicknames.member_id, agent_nicknames.agent_name, agent_nicknames.nickname FROM agent_nicknames JOIN members ON members.id = agent_nicknames.member_id WHERE members.household_id = ?1",
        params![household_id],
        nickname_from_row,
    )
    .await
}

pub async fn save_nickname(connection: &Connection, nickname: &Nickname) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_nicknames (member_id, agent_name, nickname) VALUES (?1, ?2, ?3) ON CONFLICT (member_id, agent_name) DO UPDATE SET nickname = excluded.nickname",
            params![nickname.member_id.as_str(), nickname.agent_name.as_str(), nickname.nickname.as_str()],
        )
        .await?;
    Ok(())
}
