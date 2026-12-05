use libsql::{Connection, Row, params};

use crate::platform::errors::HouseholdResult;
use crate::platform::rows::fetch_all;

const AGENTS_IN_HOUSEHOLD: &str = "SELECT agent FROM activity WHERE household_id = ?1 AND agent IS NOT NULL
    UNION SELECT agent FROM notes WHERE household_id = ?1
    UNION SELECT agent_name FROM members WHERE household_id = ?1 AND left_at IS NULL AND agent_name IS NOT NULL
    UNION SELECT oauth_apps.name FROM oauth_connections
        JOIN oauth_apps ON oauth_apps.id = oauth_connections.app_id
        JOIN members ON members.id = oauth_connections.member_id
        WHERE members.household_id = ?1 AND members.left_at IS NULL
    UNION SELECT agent_name FROM agent_avatars WHERE household_id = ?1";

pub struct StoredAgent {
    pub name: String,
    pub chosen: Option<String>,
}

fn agent_from_row(row: &Row) -> HouseholdResult<StoredAgent> {
    Ok(StoredAgent {
        name: row.get(0)?,
        chosen: row.get(1)?,
    })
}

pub async fn agents_in_household(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<StoredAgent>> {
    let statement = format!(
        "WITH known AS (SELECT MIN(agent) AS agent FROM ({AGENTS_IN_HOUSEHOLD}) GROUP BY lower(agent))
         SELECT known.agent, (SELECT avatar FROM agent_avatars WHERE household_id = ?1 AND agent_name = known.agent COLLATE NOCASE)
         FROM known ORDER BY lower(known.agent)"
    );
    fetch_all(
        connection,
        &statement,
        params![household_id],
        agent_from_row,
    )
    .await
}

pub async fn save_person_avatar(
    connection: &Connection,
    member_id: &str,
    avatar: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO member_avatars (member_id, avatar) VALUES (?1, ?2)
             ON CONFLICT (member_id) DO UPDATE SET avatar = excluded.avatar",
            params![member_id, avatar],
        )
        .await?;
    Ok(())
}

pub async fn save_agent_avatar(
    connection: &Connection,
    household_id: &str,
    agent_name: &str,
    avatar: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_avatars (household_id, agent_name, avatar) VALUES (?1, ?2, ?3)
             ON CONFLICT (household_id, agent_name) DO UPDATE SET avatar = excluded.avatar",
            params![household_id, agent_name, avatar],
        )
        .await?;
    Ok(())
}
