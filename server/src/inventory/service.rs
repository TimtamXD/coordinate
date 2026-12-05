use super::freshness::{freshness_on, is_running_low};
use super::model::{Freshness, Item, ItemView};
use super::requests::{AmountChange, ItemDraft, PlaceFilter};
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;
use crate::platform::records::{RecordKind, load, load_all};

impl Household {
    pub async fn items(&self, filter: PlaceFilter) -> HouseholdResult<Vec<ItemView>> {
        Ok(self
            .every_item()
            .await?
            .into_iter()
            .filter(|item| filter.place.is_none_or(|place| item.place == place))
            .map(|item| self.view_of(item))
            .collect())
    }

    pub async fn every_item(&self) -> HouseholdResult<Vec<Item>> {
        load_all(&*self.database.lock().await, &self.id, RecordKind::Item).await
    }

    pub async fn items_needing_attention(&self) -> HouseholdResult<Vec<ItemView>> {
        let needs_attention = |view: &ItemView| {
            matches!(view.freshness, Freshness::Expired | Freshness::UseSoon) || view.is_running_low
        };
        Ok(self
            .items(PlaceFilter::default())
            .await?
            .into_iter()
            .filter(needs_attention)
            .collect())
    }

    pub async fn add_item(&self, actor: &Actor, draft: ItemDraft) -> HouseholdResult<ItemView> {
        let item = new_item(actor, draft)?;
        self.store_item(actor, &item, format!("Added {}", item.name))
            .await?;
        Ok(self.view_of(item))
    }

    pub async fn add_items(
        &self,
        actor: &Actor,
        drafts: Vec<ItemDraft>,
    ) -> HouseholdResult<Vec<ItemView>> {
        let items = drafts
            .into_iter()
            .enumerate()
            .map(|(index, draft)| {
                new_item(actor, draft).map_err(|problem| {
                    HouseholdError::Invalid(format!("item {}: {problem}", index + 1))
                })
            })
            .collect::<HouseholdResult<Vec<Item>>>()?;
        let mut views = Vec::with_capacity(items.len());
        for item in items {
            self.store_item(actor, &item, format!("Added {}", item.name))
                .await?;
            views.push(self.view_of(item));
        }
        Ok(views)
    }

    pub async fn adjust_item(
        &self,
        actor: &Actor,
        item_id: &str,
        amount: AmountChange,
    ) -> HouseholdResult<ItemView> {
        let mut item = self.item(item_id).await?;
        item.quantity = (item.quantity + amount.change).max(0.0);
        self.store_item(
            actor,
            &item,
            format!("{} now {} {}", item.name, item.quantity, item.unit)
                .trim_end()
                .to_string(),
        )
        .await?;
        Ok(self.view_of(item))
    }

    pub async fn remove_item(&self, actor: &Actor, item_id: &str) -> HouseholdResult<()> {
        let item = self.item(item_id).await?;
        self.delete_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::Item,
                record_id: item_id,
                summary: format!("Removed {}", item.name),
            },
        )
        .await
    }

    pub async fn item_named(&self, name: &str) -> HouseholdResult<Item> {
        let wanted = name.trim().to_lowercase();
        let items: Vec<Item> =
            load_all(&*self.database.lock().await, &self.id, RecordKind::Item).await?;
        items
            .into_iter()
            .find(|item| item.name.to_lowercase() == wanted)
            .ok_or_else(|| HouseholdError::NotFound(format!("{name} in the inventory")))
    }

    async fn item(&self, item_id: &str) -> HouseholdResult<Item> {
        load(
            &*self.database.lock().await,
            &self.id,
            RecordKind::Item,
            item_id,
        )
        .await?
        .ok_or_else(|| HouseholdError::NotFound("That item".into()))
    }

    async fn store_item(&self, actor: &Actor, item: &Item, summary: String) -> HouseholdResult<()> {
        self.save_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::Item,
                record_id: &item.id,
                summary,
            },
            item,
        )
        .await
    }

    fn view_of(&self, item: Item) -> ItemView {
        let freshness = freshness_on(item.use_by, self.clock.now().date());
        let is_running_low = is_running_low(item.quantity, item.low_at);
        ItemView {
            item,
            freshness,
            is_running_low,
        }
    }
}

fn new_item(actor: &Actor, draft: ItemDraft) -> HouseholdResult<Item> {
    let name = required_text(&draft.name, "Give the item a name")?;
    if draft.quantity < 0.0 {
        return invalid("An amount can't be below zero");
    }
    Ok(Item {
        id: new_id(),
        name,
        place: draft.place,
        quantity: draft.quantity,
        unit: draft.unit.trim().to_string(),
        use_by: draft.use_by,
        low_at: draft.low_at,
        added_by: actor.member.id.clone(),
    })
}
