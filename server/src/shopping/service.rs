use super::model::{ShoppingDraft, ShoppingEntry};
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::records::{RecordKind, load, load_all};

impl Household {
    pub async fn shopping_list(&self) -> HouseholdResult<Vec<ShoppingEntry>> {
        let entries: Vec<ShoppingEntry> = load_all(
            &*self.database.lock().await,
            &self.id,
            RecordKind::ShoppingEntry,
        )
        .await?;
        Ok(entries
            .into_iter()
            .filter(|entry| entry.bought_at.is_none())
            .collect())
    }

    pub async fn add_to_shopping_list(
        &self,
        actor: &Actor,
        draft: ShoppingDraft,
    ) -> HouseholdResult<ShoppingEntry> {
        let entry = ShoppingEntry {
            id: new_id(),
            name: required_text(&draft.name, "Say what to buy")?,
            added_by: actor.member.id.clone(),
            bought_at: None,
        };
        let summary = format!("Shopping list: {}", entry.name);
        self.save_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::ShoppingEntry,
                record_id: &entry.id,
                summary,
            },
            &entry,
        )
        .await?;
        Ok(entry)
    }

    pub async fn mark_bought(
        &self,
        actor: &Actor,
        entry_id: &str,
    ) -> HouseholdResult<ShoppingEntry> {
        let mut entry: ShoppingEntry = load(
            &*self.database.lock().await,
            &self.id,
            RecordKind::ShoppingEntry,
            entry_id,
        )
        .await?
        .ok_or_else(|| HouseholdError::NotFound("That shopping list entry".into()))?;
        entry.bought_at = Some(self.clock.now());
        let summary = format!("Bought {}", entry.name);
        self.save_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::ShoppingEntry,
                record_id: entry_id,
                summary,
            },
            &entry,
        )
        .await?;
        Ok(entry)
    }
}
