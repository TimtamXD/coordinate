use std::collections::{BTreeSet, HashSet};
use std::hash::Hash;

use super::model::{Backup, CurrentLists, ListCounts, RestorePlan};
use crate::chores::model::{Cadence, Chore};
use crate::chores::requests::ChoreDraft;
use crate::inventory::model::{Item, Place};
use crate::inventory::requests::ItemDraft;
use crate::platform::errors::{HouseholdResult, invalid};
use crate::shopping::model::{ShoppingDraft, ShoppingEntry};

const LONGEST_NAME: usize = 1000;

struct SortedOut<'backup, Entry> {
    new: Vec<&'backup Entry>,
    already_here: usize,
}

fn same_words(text: &str) -> String {
    text.trim().to_lowercase()
}

fn chore_key(chore: &Chore) -> String {
    same_words(&chore.title)
}

fn item_key(item: &Item) -> (String, Place) {
    (same_words(&item.name), item.place)
}

fn shopping_key(entry: &ShoppingEntry) -> String {
    same_words(&entry.name)
}

fn sort_out<'backup, Entry, Key: Eq + Hash>(
    from_backup: impl Iterator<Item = &'backup Entry>,
    here: &[Entry],
    key_of: fn(&Entry) -> Key,
) -> SortedOut<'backup, Entry> {
    let keys_here: HashSet<Key> = here.iter().map(key_of).collect();
    let mut seen = HashSet::new();
    let mut sorted = SortedOut {
        new: Vec::new(),
        already_here: 0,
    };
    for entry in from_backup {
        let key = key_of(entry);
        let is_here = keys_here.contains(&key);
        if !seen.insert(key) {
            continue;
        }
        if is_here {
            sorted.already_here += 1;
        } else {
            sorted.new.push(entry);
        }
    }
    sorted
}

fn checked_name(name: &str, what: &str) -> HouseholdResult<()> {
    let length = name.trim().chars().count();
    if length == 0 {
        return invalid(format!(
            "{what} in this backup has no name. Nothing was changed."
        ));
    }
    if length > LONGEST_NAME {
        return invalid(format!(
            "{what} in this backup has a name over 1,000 characters. Nothing was changed."
        ));
    }
    Ok(())
}

fn check_every_name(backup: &Backup) -> HouseholdResult<()> {
    for chore in &backup.chores {
        checked_name(&chore.title, "A chore")?;
    }
    for item in &backup.fridge_and_house {
        checked_name(&item.name, "A fridge or house item")?;
        if item.quantity < 0.0 {
            return invalid(
                "A fridge or house item in this backup has an amount below zero. Nothing was changed.",
            );
        }
    }
    for entry in &backup.shopping {
        checked_name(&entry.name, "A shopping item")?;
    }
    Ok(())
}

fn is_still_to_do(chore: &&Chore) -> bool {
    !(chore.cadence == Cadence::Once && chore.done_at.is_some())
}

struct PeopleHere<'plan> {
    backup: &'plan Backup,
    current: &'plan CurrentLists<'plan>,
    not_here: BTreeSet<String>,
}

impl PeopleHere<'_> {
    fn same_person_here(&mut self, backup_person_id: &str) -> Option<String> {
        let backup_name = self
            .backup
            .people
            .iter()
            .find(|person| person.id == backup_person_id)?
            .name
            .clone();
        let found = self
            .current
            .people
            .iter()
            .find(|member| same_words(&member.name) == same_words(&backup_name))
            .map(|member| member.id.clone());
        if found.is_none() {
            self.not_here.insert(backup_name);
        }
        found
    }
}

fn chore_draft(chore: &Chore, people: &mut PeopleHere) -> ChoreDraft {
    ChoreDraft {
        title: chore.title.clone(),
        assignee_id: chore
            .assignee_id
            .as_deref()
            .and_then(|id| people.same_person_here(id)),
        cadence: Some(chore.cadence),
        minutes: Some(chore.minutes),
        starts_at: chore.starts_at,
    }
}

fn item_draft(item: &&Item) -> ItemDraft {
    ItemDraft {
        name: item.name.clone(),
        place: item.place,
        quantity: item.quantity,
        unit: item.unit.clone(),
        use_by: item.use_by,
        low_at: item.low_at,
    }
}

pub fn plan_restore(backup: &Backup, current: &CurrentLists) -> HouseholdResult<RestorePlan> {
    check_every_name(backup)?;
    let chores = sort_out(
        backup.chores.iter().filter(is_still_to_do),
        current.chores,
        chore_key,
    );
    let items = sort_out(
        backup.fridge_and_house.iter(),
        current.fridge_and_house,
        item_key,
    );
    let shopping = sort_out(
        backup
            .shopping
            .iter()
            .filter(|entry| entry.bought_at.is_none()),
        current.shopping,
        shopping_key,
    );
    let mut people = PeopleHere {
        backup,
        current,
        not_here: BTreeSet::new(),
    };
    let chore_drafts = chores
        .new
        .iter()
        .map(|chore| chore_draft(chore, &mut people))
        .collect();
    Ok(RestorePlan {
        chores: chore_drafts,
        fridge_and_house: items.new.iter().map(item_draft).collect(),
        shopping: shopping
            .new
            .iter()
            .map(|entry| ShoppingDraft {
                name: entry.name.clone(),
            })
            .collect(),
        already_here: ListCounts {
            chores: chores.already_here,
            fridge_and_house: items.already_here,
            shopping: shopping.already_here,
        },
        people_not_here: people.not_here.into_iter().collect(),
    })
}
