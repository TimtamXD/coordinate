use serde::Serialize;

use super::model::{ActivityEntry, Change};
use super::store;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::records::{RecordKind, delete_body, load_body, save, save_body};

pub struct TrackedRecord<'record> {
    pub record_kind: RecordKind,
    pub record_id: &'record str,
    pub summary: String,
}

impl Household {
    pub fn activity(&self) -> HouseholdResult<Vec<ActivityEntry>> {
        store::recent_entries(&self.database.lock())
    }

    pub fn undo(&self, entry_id: &str) -> HouseholdResult<ActivityEntry> {
        let connection = self.database.lock();
        let entry = store::entry_by_id(&connection, entry_id)?
            .ok_or_else(|| HouseholdError::NotFound("That change".into()))?;
        if entry.undone_at.is_some() {
            return Err(HouseholdError::Conflict(
                "That change was already undone".into(),
            ));
        }
        if store::has_newer_live_change(&connection, &entry)? {
            return Err(HouseholdError::Conflict(
                "Something newer changed this too. Undo that first".into(),
            ));
        }
        match &entry.before_body {
            Some(before) => save_body(&connection, entry.record_kind, &entry.record_id, before)?,
            None => delete_body(&connection, entry.record_kind, &entry.record_id)?,
        }
        store::mark_undone(&connection, entry_id, self.clock.now())?;
        store::entry_by_id(&connection, entry_id)?
            .ok_or_else(|| HouseholdError::NotFound("That change".into()))
    }

    pub(crate) fn save_tracked<T: Serialize>(
        &self,
        actor: &Actor,
        tracked: TrackedRecord<'_>,
        record: &T,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock();
        let before_body = load_body(&connection, tracked.record_kind, tracked.record_id)?;
        save(&connection, tracked.record_kind, tracked.record_id, record)?;
        let change = Change {
            summary: tracked.summary,
            record_kind: tracked.record_kind,
            record_id: tracked.record_id,
            before_body,
        };
        store::record_change(&connection, actor, change, self.clock.now())
    }

    pub(crate) fn delete_tracked(
        &self,
        actor: &Actor,
        tracked: TrackedRecord<'_>,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock();
        let before_body = load_body(&connection, tracked.record_kind, tracked.record_id)?;
        delete_body(&connection, tracked.record_kind, tracked.record_id)?;
        let change = Change {
            summary: tracked.summary,
            record_kind: tracked.record_kind,
            record_id: tracked.record_id,
            before_body,
        };
        store::record_change(&connection, actor, change, self.clock.now())
    }
}
