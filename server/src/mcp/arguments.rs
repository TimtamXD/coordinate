use chrono::{NaiveDate, NaiveDateTime};
use serde::Deserialize;

use crate::chores::model::Cadence;
use crate::inventory::model::Place;
use crate::inventory::requests::ItemDraft;

#[derive(Debug, Deserialize)]
pub struct AddChoreArguments {
    pub title: String,
    pub assignee: Option<String>,
    pub cadence: Option<Cadence>,
    pub minutes: Option<u32>,
    pub starts_at: Option<NaiveDateTime>,
}

#[derive(Debug, Deserialize)]
pub struct ChangeChoreArguments {
    pub chore_id: String,
    pub title: Option<String>,
    pub assignee: Option<String>,
    pub cadence: Option<Cadence>,
    pub minutes: Option<u32>,
    pub starts_at: Option<NaiveDateTime>,
}

#[derive(Debug, Deserialize)]
pub struct ChoreArguments {
    pub chore_id: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct RangeArguments {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}

#[derive(Debug, Default, Deserialize)]
pub struct PlaceArguments {
    pub place: Option<Place>,
}

#[derive(Debug, Deserialize)]
pub struct ChangeAmountArguments {
    pub name: String,
    pub change: f64,
}

#[derive(Debug, Deserialize)]
pub struct NameArguments {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct EntryArguments {
    pub entry_id: String,
}

#[derive(Debug, Deserialize)]
pub struct NoteArguments {
    pub transcript: String,
    #[serde(default)]
    pub summary: String,
}

#[derive(Debug, Deserialize)]
pub struct UndoArguments {
    pub change_id: String,
}

#[derive(Debug, Deserialize)]
pub struct AddItemsArguments {
    pub items: Vec<ItemDraft>,
}

#[derive(Debug, Deserialize)]
pub struct PersonArguments {
    pub person_id: String,
}

#[derive(Debug, Deserialize)]
pub struct DeleteHouseholdArguments {
    pub confirm_name: String,
}

#[derive(Debug, Deserialize)]
pub struct JoinArguments {
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct FeedbackArguments {
    pub feedback_id: String,
}

#[derive(Debug, Deserialize)]
pub struct ItemArguments {
    pub item_id: String,
}
