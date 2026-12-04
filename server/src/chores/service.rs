use chrono::NaiveDate;

use super::model::{Cadence, Chore, FairShare};
use super::requests::{ChoreChanges, ChoreDraft, DayRange};
use super::schedule::{fair_share, next_monthly, next_occurrence};
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;
use crate::platform::records::{RecordKind, load, load_all};

const DEFAULT_CHORE_MINUTES: u32 = 30;

impl Household {
    pub fn chores(&self, range: DayRange) -> HouseholdResult<Vec<Chore>> {
        if let (Some(from), Some(to)) = (range.from, range.to)
            && to < from
        {
            return invalid("The end of the week is before its start");
        }
        let chores: Vec<Chore> = load_all(&self.database.lock(), RecordKind::Chore)?;
        let mut in_range: Vec<Chore> = chores
            .into_iter()
            .filter(|chore| falls_within(chore, range))
            .collect();
        in_range.sort_by_key(|chore| chore.starts_at);
        Ok(in_range)
    }

    pub fn chores_for_member(&self, member_id: &str) -> HouseholdResult<Vec<Chore>> {
        let chores: Vec<Chore> = load_all(&self.database.lock(), RecordKind::Chore)?;
        Ok(chores
            .into_iter()
            .filter(|chore| chore.assignee_id.as_deref() == Some(member_id))
            .collect())
    }

    pub fn fair_share(&self, range: DayRange) -> HouseholdResult<Vec<FairShare>> {
        let planned: Vec<Chore> = self
            .chores(range)?
            .into_iter()
            .filter(|chore| chore.starts_at.is_some())
            .collect();
        Ok(fair_share(&planned))
    }

    pub fn add_chore(&self, actor: &Actor, draft: ChoreDraft) -> HouseholdResult<Chore> {
        let title = required_text(&draft.title, "Give the chore a name")?;
        if let Some(assignee_id) = &draft.assignee_id {
            self.ensure_member_exists(assignee_id)?;
        }
        let chore = Chore {
            id: new_id(),
            title,
            assignee_id: draft.assignee_id,
            cadence: draft.cadence.unwrap_or(Cadence::Once),
            minutes: draft.minutes.unwrap_or(DEFAULT_CHORE_MINUTES),
            starts_at: draft.starts_at,
            done_at: None,
            created_by: actor.member.id.clone(),
            first_starts_at: draft.starts_at,
        };
        self.store_chore(actor, &chore, format!("Added chore: {}", chore.title))?;
        Ok(chore)
    }

    pub fn change_chore(
        &self,
        actor: &Actor,
        chore_id: &str,
        changes: ChoreChanges,
    ) -> HouseholdResult<Chore> {
        let mut chore = self.chore(chore_id)?;
        if let Some(assignee_id) = &changes.assignee_id {
            self.ensure_member_exists(assignee_id)?;
            chore.assignee_id = Some(assignee_id.clone());
        }
        if let Some(title) = changes.title {
            chore.title = required_text(&title, "Give the chore a name")?;
        }
        chore.cadence = changes.cadence.unwrap_or(chore.cadence);
        chore.minutes = changes.minutes.unwrap_or(chore.minutes);
        if changes.starts_at.is_some() {
            chore.starts_at = changes.starts_at;
            chore.first_starts_at = changes.starts_at;
        }
        self.store_chore(actor, &chore, format!("Changed chore: {}", chore.title))?;
        Ok(chore)
    }

    pub fn finish_chore(&self, actor: &Actor, chore_id: &str) -> HouseholdResult<Chore> {
        let mut chore = self.chore(chore_id)?;
        match chore
            .starts_at
            .and_then(|starts_at| next_time_for(&chore, starts_at))
        {
            Some(next_time) => chore.starts_at = Some(next_time),
            None => chore.done_at = Some(self.clock.now()),
        }
        self.store_chore(actor, &chore, format!("Ticked off: {}", chore.title))?;
        Ok(chore)
    }

    pub fn remove_chore(&self, actor: &Actor, chore_id: &str) -> HouseholdResult<()> {
        let chore = self.chore(chore_id)?;
        self.delete_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::Chore,
                record_id: chore_id,
                summary: format!("Removed chore: {}", chore.title),
            },
        )
    }

    fn chore(&self, chore_id: &str) -> HouseholdResult<Chore> {
        load(&self.database.lock(), RecordKind::Chore, chore_id)?
            .ok_or_else(|| HouseholdError::NotFound("That chore".into()))
    }

    fn store_chore(&self, actor: &Actor, chore: &Chore, summary: String) -> HouseholdResult<()> {
        self.save_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::Chore,
                record_id: &chore.id,
                summary,
            },
            chore,
        )
    }
}

fn next_time_for(chore: &Chore, starts_at: chrono::NaiveDateTime) -> Option<chrono::NaiveDateTime> {
    match (chore.cadence, chore.first_starts_at) {
        (Cadence::Monthly, Some(first_starts_at)) => Some(next_monthly(first_starts_at, starts_at)),
        _ => next_occurrence(chore.cadence, starts_at),
    }
}

fn falls_within(chore: &Chore, range: DayRange) -> bool {
    let Some(starts_at) = chore.starts_at else {
        return chore.done_at.is_none();
    };
    let day: NaiveDate = starts_at.date();
    range.from.is_none_or(|from| day >= from) && range.to.is_none_or(|to| day <= to)
}
