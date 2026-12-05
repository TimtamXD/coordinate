use super::model::{Account, AccountDeletion};
use super::store::delete_account;
use crate::coordinate::Coordinate;
use crate::households::store::{delete_household, household_with_id};
use crate::members::model::Role;
use crate::members::store::{forget_account, memberships_of, owner_count, people_count};
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::rows::stored_time;

impl Coordinate {
    async fn households_only_this_account_is_in(
        &self,
        account: &Account,
    ) -> HouseholdResult<Vec<String>> {
        let connection = self.database.lock().await;
        let mut households = Vec::new();
        for membership in memberships_of(&connection, &account.id).await? {
            if people_count(&connection, &membership.household_id).await? == 1 {
                households.push(membership.household_id);
            }
        }
        Ok(households)
    }

    pub async fn delete_account(
        &self,
        account: &Account,
        deletion: AccountDeletion,
    ) -> HouseholdResult<()> {
        self.confirm_password(account, &deletion.password).await?;
        for household_id in self.households_only_this_account_is_in(account).await? {
            self.require_no_running_plan(&household_id).await?;
        }
        let connection = self.database.lock().await;
        let transaction = connection.transaction().await?;
        for membership in memberships_of(&transaction, &account.id).await? {
            let people = people_count(&transaction, &membership.household_id).await?;
            if people == 1 {
                delete_household(&transaction, &membership.household_id).await?;
                continue;
            }
            let is_only_owner = membership.role == Role::Owner
                && owner_count(&transaction, &membership.household_id).await? == 1;
            if is_only_owner {
                let name = household_with_id(&transaction, &membership.household_id)
                    .await?
                    .map(|household| household.name)
                    .unwrap_or_default();
                return Err(HouseholdError::Conflict(format!(
                    "You're the only owner of {name}. Make someone else an owner first."
                )));
            }
        }
        forget_account(&transaction, &account.id, &stored_time(self.clock.now())).await?;
        delete_account(&transaction, &account.id).await?;
        transaction.commit().await?;
        Ok(())
    }
}
