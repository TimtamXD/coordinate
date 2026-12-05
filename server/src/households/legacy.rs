use super::model::{
    HomeFromBeforeAccounts, Hosting, HouseholdName, ServerStatus, StartedHousehold,
};
use super::store::household_from_before_accounts;
use crate::accounts::model::Account;
use crate::coordinate::Coordinate;
use crate::members::model::Role;
use crate::members::store::{claim_person, unclaimed_people};
use crate::platform::errors::{HouseholdError, HouseholdResult};

const ON_THIS_COMPUTER_ONLY: &str = "Claim your home on the computer running Coordinate";

impl Coordinate {
    pub async fn status(&self, is_on_this_computer: bool) -> HouseholdResult<ServerStatus> {
        let home_from_before_accounts = if self.may_claim_here(is_on_this_computer) {
            self.home_from_before_accounts().await?
        } else {
            None
        };
        Ok(ServerStatus {
            hosting: self.hosting(),
            tunnel: self.tunnel(),
            home_from_before_accounts,
        })
    }

    pub async fn claim_home_from_before(
        &self,
        account: &Account,
        member_id: &str,
        is_on_this_computer: bool,
    ) -> HouseholdResult<StartedHousehold> {
        if !self.may_claim_here(is_on_this_computer) {
            return Err(HouseholdError::Forbidden(ON_THIS_COMPUTER_ONLY.into()));
        }
        let household = {
            let connection = self.database.lock().await;
            let household = household_from_before_accounts(&connection)
                .await?
                .ok_or_else(|| HouseholdError::NotFound("A home from before accounts".into()))?;
            let is_unclaimed = unclaimed_people(&connection, &household.id)
                .await?
                .iter()
                .any(|person| person.id == member_id);
            if !is_unclaimed {
                return Err(HouseholdError::NotFound("That person".into()));
            }
            claim_person(&connection, member_id, &account.id, Role::Owner).await?;
            household
        };
        let code = self.make_new_join_code(&household.id).await?;
        Ok(StartedHousehold {
            household: HouseholdName {
                id: household.id,
                name: household.name,
            },
            join_code: code.join_code,
            join_code_expires_at: code.join_code_expires_at,
        })
    }

    fn may_claim_here(&self, is_on_this_computer: bool) -> bool {
        self.hosting() == Hosting::Home && is_on_this_computer
    }

    async fn home_from_before_accounts(&self) -> HouseholdResult<Option<HomeFromBeforeAccounts>> {
        let connection = self.database.lock().await;
        let Some(household) = household_from_before_accounts(&connection).await? else {
            return Ok(None);
        };
        Ok(Some(HomeFromBeforeAccounts {
            name: household.name,
            people: unclaimed_people(&connection, &household.id).await?,
        }))
    }
}
