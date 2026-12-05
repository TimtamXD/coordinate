use libsql::{Connection, Row, params};

use super::model::{HouseholdRow, InviteRow, InvitedTo};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::fetch_optional;

fn invite_from_row(row: &Row) -> HouseholdResult<InviteRow> {
    Ok(InviteRow {
        nonce: row.get(0)?,
        expires_at: row.get(1)?,
    })
}

fn invited_to_from_row(row: &Row) -> HouseholdResult<InvitedTo> {
    Ok(InvitedTo {
        household: HouseholdRow {
            id: row.get(0)?,
            name: row.get(1)?,
        },
        invited_by: row.get(2)?,
    })
}

pub async fn live_invite(
    connection: &Connection,
    household_id: &str,
    now: &str,
) -> HouseholdResult<Option<InviteRow>> {
    fetch_optional(
        connection,
        "SELECT nonce, expires_at FROM household_invites WHERE household_id = ?1 AND expires_at > ?2",
        params![household_id, now],
        invite_from_row,
    )
    .await
}

pub struct NewInvite<'invite> {
    pub household_id: &'invite str,
    pub nonce: &'invite str,
    pub token_hash: &'invite str,
    pub made_by_member_id: &'invite str,
    pub expires_at: &'invite str,
}

pub async fn replace_invite(connection: &Connection, invite: NewInvite<'_>) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT OR REPLACE INTO household_invites (household_id, nonce, token_hash, made_by_member_id, expires_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![invite.household_id, invite.nonce, invite.token_hash, invite.made_by_member_id, invite.expires_at],
        )
        .await?;
    Ok(())
}

pub async fn forget_invite(connection: &Connection, household_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM household_invites WHERE household_id = ?1",
            params![household_id],
        )
        .await?;
    Ok(())
}

pub async fn household_with_invite(
    connection: &Connection,
    token_hash: &str,
    now: &str,
) -> HouseholdResult<Option<InvitedTo>> {
    fetch_optional(
        connection,
        "SELECT households.id, households.name, members.name FROM household_invites JOIN households ON households.id = household_invites.household_id JOIN members ON members.id = household_invites.made_by_member_id WHERE household_invites.token_hash = ?1 AND household_invites.expires_at > ?2",
        params![token_hash, now],
        invited_to_from_row,
    )
    .await
}
