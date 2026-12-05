use serde::Serialize;

use super::model::{ActivityEntry, Change};
use super::store;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::records::{RecordKind, delete_body, load_body, save, save_body};

const RECENT_ACTIVITY_LIMIT: i64 = 50;

pub struct TrackedRecord<'record> {
    pub record_kind: RecordKind,
    pub record_id: &'record str,
    pub summary: String,
}

impl Household {
    pub async fn activity(&self) -> HouseholdResult<Vec<ActivityEntry>> {
        self.newest_changes(RECENT_ACTIVITY_LIMIT).await
    }

    pub async fn newest_changes(&self, limit: i64) -> HouseholdResult<Vec<ActivityEntry>> {
        store::recent_entries(&*self.database.lock().await, &self.id, limit).await
    }

    pub async fn undo(&self, entry_id: &str) -> HouseholdResult<ActivityEntry> {
        let connection = self.database.lock().await;
        let entry = store::entry_by_id(&connection, &self.id, entry_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That change".into()))?;
        if entry.undone_at.is_some() {
            return Err(HouseholdError::Conflict(
                "That change was already undone".into(),
            ));
        }
        if store::has_newer_live_change(&connection, &entry).await? {
            return Err(HouseholdError::Conflict(
                "Something newer changed this too. Undo that first".into(),
            ));
        }
        match &entry.before_body {
            Some(before) => {
                save_body(
                    &connection,
                    &self.id,
                    entry.record_kind,
                    &entry.record_id,
                    before,
                )
                .await?
            }
            None => delete_body(&connection, &self.id, entry.record_kind, &entry.record_id).await?,
        }
        store::mark_undone(&connection, entry_id, self.clock.now()).await?;
        store::entry_by_id(&connection, &self.id, entry_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That change".into()))
    }

    pub(crate) async fn save_tracked<T: Serialize>(
        &self,
        actor: &Actor,
        tracked: TrackedRecord<'_>,
        record: &T,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        let before_body = load_body(
            &connection,
            &self.id,
            tracked.record_kind,
            tracked.record_id,
        )
        .await?;
        save(
            &connection,
            &self.id,
            tracked.record_kind,
            tracked.record_id,
            record,
        )
        .await?;
        let change = Change {
            summary: tracked.summary,
            record_kind: tracked.record_kind,
            record_id: tracked.record_id,
            before_body,
        };
        store::record_change(&connection, &self.id, actor, change, self.clock.now()).await
    }

    pub(crate) async fn delete_tracked(
        &self,
        actor: &Actor,
        tracked: TrackedRecord<'_>,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        let before_body = load_body(
            &connection,
            &self.id,
            tracked.record_kind,
            tracked.record_id,
        )
        .await?;
        delete_body(
            &connection,
            &self.id,
            tracked.record_kind,
            tracked.record_id,
        )
        .await?;
        let change = Change {
            summary: tracked.summary,
            record_kind: tracked.record_kind,
            record_id: tracked.record_id,
            before_body,
        };
        store::record_change(&connection, &self.id, actor, change, self.clock.now()).await
    }
}
