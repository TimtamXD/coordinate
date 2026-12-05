use chrono::Duration;

use super::join_codes::{JOIN_CODE_DIGITS, tidy_join_code};
use super::model::{HouseholdName, HouseholdRow, JoinedHousehold, NewJoinCode, StartedHousehold};
use super::store::{
    JoinCodeRow, household_with_code, households_for_account, insert_household, replace_join_code,
};
use crate::accounts::model::Account;
use crate::accounts::rules::tidy_name;
use crate::attempts::limits::{
    EVERYONE, WRONG_CODES_BY_ACCOUNT, WRONG_CODES_BY_NETWORK, WRONG_CODES_EVERYWHERE,
};
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
use crate::members::model::{NewMemberRow, Role};
use crate::members::store::{add_member, member_for_account, unclaimed_people};
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::rows::stored_time;
use crate::platform::secrets::random_digits;

const JOIN_CODE_LASTS: Duration = Duration::days(7);
const MOST_HOUSEHOLDS: usize = 10;
const WRONG_CODE: &str = "That code doesn't open a household. It may be mistyped or more than 7 days old. Ask for a new one.";
const TOO_MANY_CODES: &str = "Too many wrong codes. Joining is paused for an hour.";
const TOO_MANY_HOUSEHOLDS: &str =
    "You're in 10 households already. Leave one before starting or joining another.";

impl Coordinate {
    pub async fn start_household(
        &self,
        account: &Account,
        name: &str,
    ) -> HouseholdResult<StartedHousehold> {
        let name = tidy_name(name, "Give your household a name")?;
        let connection = self.database.lock().await;
        if households_for_account(&connection, &account.id)
            .await?
            .len()
            >= MOST_HOUSEHOLDS
        {
            return Err(HouseholdError::Conflict(TOO_MANY_HOUSEHOLDS.into()));
        }
        let household = HouseholdRow { id: new_id(), name };
        let code = self.fresh_join_code();
        let now = stored_time(self.clock.now());
        insert_household(
            &connection,
            &household,
            code.row(&self.secret_code(&code.code)),
            &now,
        )
        .await?;
        add_member(
            &connection,
            NewMemberRow {
                household_id: &household.id,
                account_id: &account.id,
                name: &account.name,
                role: Role::Owner,
                joined_at: &now,
            },
        )
        .await?;
        Ok(StartedHousehold {
            household: HouseholdName {
                id: household.id,
                name: household.name,
            },
            join_code: code.code,
            join_code_expires_at: code.expires_at,
        })
    }

    pub async fn join_household(
        &self,
        account: &Account,
        typed_code: &str,
        network: &str,
    ) -> HouseholdResult<JoinedHousehold> {
        let code = tidy_join_code(typed_code)?;
        let guesses = [
            Subject {
                limit: WRONG_CODES_BY_ACCOUNT,
                who: &account.id,
            },
            Subject {
                limit: WRONG_CODES_BY_NETWORK,
                who: network,
            },
            Subject {
                limit: WRONG_CODES_EVERYWHERE,
                who: EVERYONE,
            },
        ];
        let connection = self.database.lock().await;
        self.ensure_not_paused(&connection, &guesses, TOO_MANY_CODES)
            .await?;
        let now = stored_time(self.clock.now());
        let Some(household) =
            household_with_code(&connection, &self.secret_code(&code), &now).await?
        else {
            self.note_attempts(&connection, &guesses).await?;
            return Err(HouseholdError::NoMatch(WRONG_CODE.into()));
        };
        if member_for_account(&connection, &household.id, &account.id)
            .await?
            .is_some()
        {
            return Err(HouseholdError::Conflict(
                "You're already in this household".into(),
            ));
        }
        if households_for_account(&connection, &account.id)
            .await?
            .len()
            >= MOST_HOUSEHOLDS
        {
            return Err(HouseholdError::Conflict(TOO_MANY_HOUSEHOLDS.into()));
        }
        add_member(
            &connection,
            NewMemberRow {
                household_id: &household.id,
                account_id: &account.id,
                name: &account.name,
                role: Role::Member,
                joined_at: &now,
            },
        )
        .await?;
        Ok(JoinedHousehold {
            unclaimed_people: unclaimed_people(&connection, &household.id).await?,
            household: HouseholdName {
                id: household.id,
                name: household.name,
            },
        })
    }

    pub(crate) async fn make_new_join_code(
        &self,
        household_id: &str,
    ) -> HouseholdResult<NewJoinCode> {
        let code = self.fresh_join_code();
        let connection = self.database.lock().await;
        replace_join_code(
            &connection,
            household_id,
            code.row(&self.secret_code(&code.code)),
        )
        .await?;
        Ok(NewJoinCode {
            join_code: code.code,
            join_code_expires_at: code.expires_at,
        })
    }

    fn fresh_join_code(&self) -> FreshCode {
        FreshCode {
            code: random_digits(JOIN_CODE_DIGITS),
            expires_at: stored_time(self.clock.now() + JOIN_CODE_LASTS),
        }
    }

    fn secret_code(&self, code: &str) -> String {
        self.secret.sign(&format!("join-code|{code}"))
    }
}

struct FreshCode {
    code: String,
    expires_at: String,
}

impl FreshCode {
    fn row<'code>(&'code self, code_hash: &'code str) -> JoinCodeRow<'code> {
        JoinCodeRow {
            code_hash,
            expires_at: &self.expires_at,
        }
    }
}
