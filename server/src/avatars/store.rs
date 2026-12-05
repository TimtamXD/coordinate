use libsql::{Connection, Row, params};

use super::model::ChosenAgentAvatar;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::fetch_all;

fn chosen_from_row(row: &Row) -> HouseholdResult<ChosenAgentAvatar> {
    Ok(ChosenAgentAvatar {
        member_id: row.get(0)?,
        agent_name: row.get(1)?,
        avatar: row.get(2)?,
    })
}

pub async fn agent_avatars_in(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<ChosenAgentAvatar>> {
    fetch_all(
        connection,
        "SELECT agent_avatars.member_id, agent_avatars.agent_name, agent_avatars.avatar FROM agent_avatars JOIN members ON members.id = agent_avatars.member_id WHERE members.household_id = ?1",
        params![household_id],
        chosen_from_row,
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
    chosen: &ChosenAgentAvatar,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_avatars (member_id, agent_name, avatar) VALUES (?1, ?2, ?3)
             ON CONFLICT (member_id, agent_name) DO UPDATE SET avatar = excluded.avatar",
            params![
                chosen.member_id.as_str(),
                chosen.agent_name.as_str(),
                chosen.avatar.as_str()
            ],
        )
        .await?;
    Ok(())
}
