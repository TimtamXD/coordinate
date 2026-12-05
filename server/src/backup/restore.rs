use super::model::{Backup, CurrentLists, ListCounts, RestorePlan, RestoreSummary};
use super::restore_plan::plan_restore;
use crate::chores::requests::DayRange;
use crate::household::Household;
use crate::households::management::require_owner;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreStep {
    Preview,
    Restore,
}

fn summary_of(backup: &Backup, plan: &RestorePlan, step: RestoreStep) -> RestoreSummary {
    RestoreSummary {
        from_household: backup.household.name.clone(),
        made_at: backup.made_at,
        adds: ListCounts {
            chores: plan.chores.len(),
            fridge_and_house: plan.fridge_and_house.len(),
            shopping: plan.shopping.len(),
        },
        already_here: plan.already_here,
        people_not_here: plan.people_not_here.clone(),
        is_restored: step == RestoreStep::Restore,
    }
}

impl Household {
    pub async fn restore_backup(
        &self,
        actor: &Actor,
        backup: &Backup,
        step: RestoreStep,
    ) -> HouseholdResult<RestoreSummary> {
        require_owner(actor)?;
        let plan = self.plan_restore_of(backup).await?;
        let summary = summary_of(backup, &plan, step);
        if step == RestoreStep::Restore {
            self.add_everything_in(actor, plan).await?;
        }
        Ok(summary)
    }

    async fn plan_restore_of(&self, backup: &Backup) -> HouseholdResult<RestorePlan> {
        let people = self.members().await?;
        let chores = self.chores(DayRange::default()).await?;
        let items = self.every_item().await?;
        let shopping = self.shopping_list().await?;
        let current = CurrentLists {
            people: &people,
            chores: &chores,
            fridge_and_house: &items,
            shopping: &shopping,
        };
        plan_restore(backup, &current)
    }

    async fn add_everything_in(&self, actor: &Actor, plan: RestorePlan) -> HouseholdResult<()> {
        self.add_items(actor, plan.fridge_and_house).await?;
        for chore in plan.chores {
            self.add_chore(actor, chore).await?;
        }
        for entry in plan.shopping {
            self.add_to_shopping_list(actor, entry).await?;
        }
        Ok(())
    }
}
