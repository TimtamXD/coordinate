use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{StoredPlan, StripeSubscription};
use super::rules::trial_end_for;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::rows::{
    fetch_all, fetch_optional, optional_time_column, stored_time, time_column,
};

const PLAN_COLUMNS: &str = "trial_ends_at, had_trial, customer_id, subscription_id, subscription_status, plan, paid_until, cancels_at_period_end";

fn plan_from_row(row: &Row) -> HouseholdResult<StoredPlan> {
    Ok(StoredPlan {
        trial_ends_at: time_column(row, 0)?,
        had_trial: row.get::<i64>(1)? != 0,
        customer_id: row.get(2)?,
        subscription_id: row.get(3)?,
        subscription_status: row.get(4)?,
        plan: row.get(5)?,
        paid_until: optional_time_column(row, 6)?,
        cancels_at_period_end: row.get::<i64>(7)? != 0,
    })
}

fn text_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

fn time_from_row(row: &Row) -> HouseholdResult<NaiveDateTime> {
    time_column(row, 0)
}

async fn stored_plan(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Option<StoredPlan>> {
    fetch_optional(
        connection,
        &format!("SELECT {PLAN_COLUMNS} FROM household_plans WHERE household_id = ?1"),
        params![household_id],
        plan_from_row,
    )
    .await
}

async fn founding_owner(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Option<String>> {
    fetch_optional(
        connection,
        "SELECT account_id FROM members WHERE household_id = ?1 AND role = 'owner' AND account_id IS NOT NULL ORDER BY joined_at, rowid LIMIT 1",
        params![household_id],
        text_from_row,
    )
    .await
}

async fn is_first_household_of(
    connection: &Connection,
    account_id: &str,
    household_id: &str,
) -> HouseholdResult<bool> {
    connection
        .execute(
            "INSERT OR IGNORE INTO billing_trials (account_id, household_id) VALUES (?1, ?2)",
            params![account_id, household_id],
        )
        .await?;
    let trial_household = fetch_optional(
        connection,
        "SELECT household_id FROM billing_trials WHERE account_id = ?1",
        params![account_id],
        text_from_row,
    )
    .await?;
    Ok(trial_household.as_deref() == Some(household_id))
}

async fn require_household(connection: &Connection, household_id: &str) -> HouseholdResult<()> {
    fetch_optional(
        connection,
        "SELECT created_at FROM households WHERE id = ?1",
        params![household_id],
        time_from_row,
    )
    .await?
    .map(|_| ())
    .ok_or_else(|| HouseholdError::NotFound("That household".into()))
}

pub async fn plan_for(
    connection: &Connection,
    household_id: &str,
    now: NaiveDateTime,
) -> HouseholdResult<StoredPlan> {
    if let Some(plan) = stored_plan(connection, household_id).await? {
        return Ok(plan);
    }
    require_household(connection, household_id).await?;
    let had_trial = match founding_owner(connection, household_id).await? {
        Some(account_id) => is_first_household_of(connection, &account_id, household_id).await?,
        None => true,
    };
    let trial_ends_at = if had_trial { trial_end_for(now) } else { now };
    connection
        .execute(
            "INSERT OR IGNORE INTO household_plans (household_id, trial_ends_at, had_trial, updated_at) VALUES (?1, ?2, ?3, ?4)",
            params![household_id, stored_time(trial_ends_at), had_trial as i64, stored_time(now)],
        )
        .await?;
    stored_plan(connection, household_id)
        .await?
        .ok_or_else(|| HouseholdError::Corrupt("the household's plan".into()))
}

pub async fn remember_customer(
    connection: &Connection,
    household_id: &str,
    customer_id: &str,
    subscription_id: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE household_plans SET customer_id = ?2, subscription_id = ?3 WHERE household_id = ?1",
            params![household_id, customer_id, subscription_id],
        )
        .await?;
    Ok(())
}

pub struct SubscriptionUpdate<'update> {
    pub subscription: &'update StripeSubscription,
    pub plan: Option<&'static str>,
    pub paid_until: Option<NaiveDateTime>,
    pub now: NaiveDateTime,
}

pub async fn remember_subscription(
    connection: &Connection,
    household_id: &str,
    update: SubscriptionUpdate<'_>,
) -> HouseholdResult<()> {
    let subscription = update.subscription;
    connection
        .execute(
            "UPDATE household_plans SET customer_id = ?2, subscription_id = ?3, subscription_status = ?4, plan = ?5, paid_until = ?6, cancels_at_period_end = ?7, updated_at = ?8 WHERE household_id = ?1",
            params![
                household_id,
                subscription.customer_id.as_str(),
                subscription.id.as_str(),
                subscription.status.as_str(),
                update.plan,
                update.paid_until.map(stored_time),
                subscription.cancels_at_period_end as i64,
                stored_time(update.now)
            ],
        )
        .await?;
    Ok(())
}

pub async fn owner_names(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<String>> {
    fetch_all(
        connection,
        "SELECT name FROM members WHERE household_id = ?1 AND role = 'owner' AND left_at IS NULL ORDER BY joined_at, rowid",
        params![household_id],
        text_from_row,
    )
    .await
}

pub async fn account_email(
    connection: &Connection,
    account_id: &str,
) -> HouseholdResult<Option<String>> {
    fetch_optional(
        connection,
        "SELECT email FROM accounts WHERE id = ?1",
        params![account_id],
        text_from_row,
    )
    .await
}
