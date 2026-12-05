use super::model::{Access, Actor, Member};
use super::store::{member_for_account, member_with_id, member_with_key, remember_agent};
use crate::accounts::model::Account;
use crate::coordinate::Coordinate;
use crate::household::Household;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::fingerprint;

const CALENDAR_SIGNATURE_LENGTH: usize = 32;

pub struct HouseholdAccess {
    pub household: Household,
    pub actor: Actor,
}

impl Coordinate {
    pub async fn dashboard_access(
        &self,
        account: &Account,
        household_id: &str,
    ) -> HouseholdResult<HouseholdAccess> {
        let member = member_for_account(&*self.database.lock().await, household_id, &account.id)
            .await?
            .ok_or(HouseholdError::NotInHousehold)?;
        Ok(HouseholdAccess {
            household: self.household(&member.household_id),
            actor: Actor {
                member,
                agent: None,
                access: Access::Dashboard,
            },
        })
    }

    pub async fn agent_access(&self, key: &str) -> HouseholdResult<HouseholdAccess> {
        let member_with_this_key =
            member_with_key(&*self.database.lock().await, &fingerprint(key)).await?;
        let Some(member) = member_with_this_key else {
            return self.app_access(key).await;
        };
        Ok(HouseholdAccess {
            household: self.household(&member.household_id),
            actor: Actor {
                agent: member.agent_name.clone(),
                member,
                access: Access::Agent,
            },
        })
    }

    pub async fn remember_agent(&self, key: &str, agent_name: &str) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        if let Some(member) = member_with_key(&connection, &fingerprint(key)).await? {
            remember_agent(&connection, &member.id, agent_name).await?;
        }
        Ok(())
    }

    pub async fn calendar_access(&self, feed_name: &str) -> HouseholdResult<(Household, Member)> {
        let not_found = || HouseholdError::NotFound("That calendar".into());
        let (member_id, signature) = feed_name.split_once('.').ok_or_else(not_found)?;
        let connection = self.database.lock().await;
        let member = member_with_id(&connection, member_id)
            .await?
            .ok_or_else(not_found)?;
        if !same_text(
            &calendar_signature(&self.household(&member.household_id), &member),
            signature,
        ) {
            return Err(not_found());
        }
        Ok((self.household(&member.household_id), member))
    }
}

pub fn calendar_signature(household: &Household, member: &Member) -> String {
    let signature = household.secret.sign(&format!(
        "calendar|{}|{}",
        member.id, member.calendar_version
    ));
    signature[..CALENDAR_SIGNATURE_LENGTH].to_string()
}

fn same_text(expected: &str, given: &str) -> bool {
    expected.len() == given.len()
        && expected
            .bytes()
            .zip(given.bytes())
            .fold(0u8, |difference, (left, right)| difference | (left ^ right))
            == 0
}
