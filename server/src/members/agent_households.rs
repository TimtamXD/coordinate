use super::model::Actor;
use super::store::{member_for_account, replace_key};
use crate::accounts::model::Account;
use crate::accounts::store::account_with_id;
use crate::coordinate::Coordinate;
use crate::households::model::HouseholdSummary;
use crate::households::store::households_for_account;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::{fingerprint, random_token};

const NOT_CLAIMED: &str =
    "This person isn't linked to an account yet. Claim them in the dashboard first.";

impl Coordinate {
    pub async fn account_behind(&self, actor: &Actor) -> HouseholdResult<Account> {
        let not_claimed = || HouseholdError::Forbidden(NOT_CLAIMED.into());
        let account_id = actor.member.account_id.as_deref().ok_or_else(not_claimed)?;
        account_with_id(&*self.database.lock().await, account_id)
            .await?
            .map(|stored| stored.account)
            .ok_or_else(not_claimed)
    }

    pub async fn households_of(&self, account: &Account) -> HouseholdResult<Vec<HouseholdSummary>> {
        households_for_account(&*self.database.lock().await, &account.id).await
    }

    pub async fn new_agent_key_in(
        &self,
        account: &Account,
        household_id: &str,
    ) -> HouseholdResult<String> {
        let connection = self.database.lock().await;
        let member = member_for_account(&connection, household_id, &account.id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("Your place in that household".into()))?;
        let key = random_token();
        replace_key(&connection, &member.id, &fingerprint(&key)).await?;
        Ok(key)
    }
}
