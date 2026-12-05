use libsql::{Connection, Row, params};

use super::model::{Member, NewMemberRow, Role, UnclaimedPerson};
use crate::avatars::choices::person_avatar;
use crate::notifications::device_store::forget_notifications_of;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::rows::{count_of, fetch_all, fetch_optional};

const MEMBER_COLUMNS: &str = "id, name, colour, role, household_id, account_id, agent_name, calendar_version, (SELECT avatar FROM member_avatars WHERE member_avatars.member_id = members.id)";
const PERSON_COLOURS: [&str; 6] = ["sky", "salmon", "pink", "butter", "mint", "lilac"];
const FORMER_MEMBER: &str = "Former member";

fn role_from(stored: &str) -> Role {
    match stored {
        "owner" => Role::Owner,
        _ => Role::Member,
    }
}

pub fn stored_role(role: Role) -> &'static str {
    match role {
        Role::Owner => "owner",
        Role::Member => "member",
    }
}

fn member_from_row(row: &Row) -> HouseholdResult<Member> {
    let id: String = row.get(0)?;
    Ok(Member {
        avatar: person_avatar(&id, row.get(8)?),
        id,
        name: row.get(1)?,
        colour: row.get(2)?,
        role: role_from(&row.get::<String>(3)?),
        household_id: row.get(4)?,
        account_id: row.get(5)?,
        agent_name: row.get(6)?,
        calendar_version: row.get(7)?,
    })
}

fn unclaimed_from_row(row: &Row) -> HouseholdResult<UnclaimedPerson> {
    Ok(UnclaimedPerson {
        id: row.get(0)?,
        name: row.get(1)?,
    })
}

async fn one_member(
    connection: &Connection,
    condition: &str,
    values: impl libsql::params::IntoParams,
) -> HouseholdResult<Option<Member>> {
    let statement =
        format!("SELECT {MEMBER_COLUMNS} FROM members WHERE left_at IS NULL AND {condition}");
    fetch_optional(connection, &statement, values, member_from_row).await
}

pub async fn add_member(connection: &Connection, row: NewMemberRow<'_>) -> HouseholdResult<Member> {
    let people_so_far = count_of(
        connection,
        "SELECT COUNT(*) FROM members WHERE household_id = ?1",
        params![row.household_id],
    )
    .await?;
    let colour = PERSON_COLOURS[people_so_far as usize % PERSON_COLOURS.len()];
    let id = new_id();
    connection
        .execute(
            "INSERT INTO members (id, household_id, account_id, name, colour, role, joined_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id.as_str(), row.household_id, row.account_id, row.name, colour, stored_role(row.role), row.joined_at],
        )
        .await?;
    one_member(connection, "id = ?1", params![id])
        .await?
        .ok_or_else(|| HouseholdError::Corrupt("new member missing".into()))
}

pub async fn member_for_account(
    connection: &Connection,
    household_id: &str,
    account_id: &str,
) -> HouseholdResult<Option<Member>> {
    one_member(
        connection,
        "household_id = ?1 AND account_id = ?2",
        params![household_id, account_id],
    )
    .await
}

pub async fn member_with_key(
    connection: &Connection,
    key_hash: &str,
) -> HouseholdResult<Option<Member>> {
    one_member(connection, "key_hash = ?1", params![key_hash]).await
}

pub async fn member_with_id(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<Option<Member>> {
    one_member(connection, "id = ?1", params![member_id]).await
}

pub async fn member_in(
    connection: &Connection,
    household_id: &str,
    member_id: &str,
) -> HouseholdResult<Option<Member>> {
    one_member(
        connection,
        "household_id = ?1 AND id = ?2",
        params![household_id, member_id],
    )
    .await
}

pub async fn members_of(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<Member>> {
    let statement = format!(
        "SELECT {MEMBER_COLUMNS} FROM members WHERE left_at IS NULL AND household_id = ?1 ORDER BY joined_at, rowid"
    );
    fetch_all(
        connection,
        &statement,
        params![household_id],
        member_from_row,
    )
    .await
}

pub async fn memberships_of(
    connection: &Connection,
    account_id: &str,
) -> HouseholdResult<Vec<Member>> {
    let statement =
        format!("SELECT {MEMBER_COLUMNS} FROM members WHERE left_at IS NULL AND account_id = ?1");
    fetch_all(connection, &statement, params![account_id], member_from_row).await
}

pub async fn unclaimed_people(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<UnclaimedPerson>> {
    fetch_all(
        connection,
        "SELECT id, name FROM members WHERE left_at IS NULL AND account_id IS NULL AND household_id = ?1 ORDER BY joined_at, rowid",
        params![household_id],
        unclaimed_from_row,
    )
    .await
}

pub async fn owner_count(connection: &Connection, household_id: &str) -> HouseholdResult<i64> {
    count_of(connection, "SELECT COUNT(*) FROM members WHERE left_at IS NULL AND role = 'owner' AND household_id = ?1", params![household_id]).await
}

pub async fn people_count(connection: &Connection, household_id: &str) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM members WHERE left_at IS NULL AND household_id = ?1",
        params![household_id],
    )
    .await
}

pub async fn replace_key(
    connection: &Connection,
    member_id: &str,
    key_hash: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE members SET key_hash = ?1 WHERE id = ?2",
            params![key_hash, member_id],
        )
        .await?;
    Ok(())
}

pub async fn change_role(
    connection: &Connection,
    member_id: &str,
    role: Role,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE members SET role = ?1 WHERE id = ?2",
            params![stored_role(role), member_id],
        )
        .await?;
    Ok(())
}

pub async fn mark_left(
    connection: &Connection,
    member_id: &str,
    left_at: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE members SET left_at = ?1, key_hash = NULL, calendar_version = calendar_version + 1 WHERE id = ?2",
            params![left_at, member_id],
        )
        .await?;
    forget_notifications_of(connection, member_id).await
}

fn id_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

pub async fn forget_account(
    connection: &Connection,
    account_id: &str,
    left_at: &str,
) -> HouseholdResult<()> {
    let member_ids = fetch_all(
        connection,
        "SELECT id FROM members WHERE account_id = ?1",
        params![account_id],
        id_from_row,
    )
    .await?;
    for member_id in member_ids {
        forget_notifications_of(connection, &member_id).await?;
    }
    connection
        .execute(
            "UPDATE members SET name = ?1, account_id = NULL, agent_name = NULL, key_hash = NULL, left_at = COALESCE(left_at, ?2), calendar_version = calendar_version + 1 WHERE account_id = ?3",
            params![FORMER_MEMBER, left_at, account_id],
        )
        .await?;
    Ok(())
}

pub async fn claim_person(
    connection: &Connection,
    member_id: &str,
    account_id: &str,
    role: Role,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE members SET account_id = ?1, role = ?2 WHERE id = ?3 AND account_id IS NULL",
            params![account_id, stored_role(role), member_id],
        )
        .await?;
    Ok(())
}

pub async fn remove_member_row(connection: &Connection, member_id: &str) -> HouseholdResult<()> {
    connection
        .execute("DELETE FROM members WHERE id = ?1", params![member_id])
        .await?;
    Ok(())
}

pub async fn remember_agent(
    connection: &Connection,
    member_id: &str,
    agent_name: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE members SET agent_name = ?1 WHERE id = ?2",
            params![agent_name, member_id],
        )
        .await?;
    Ok(())
}
