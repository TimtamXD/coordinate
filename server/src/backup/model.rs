use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::chores::model::Chore;
use crate::chores::requests::ChoreDraft;
use crate::inventory::model::Item;
use crate::inventory::requests::ItemDraft;
use crate::members::model::{Member, Role};
use crate::shopping::model::{ShoppingDraft, ShoppingEntry};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backup {
    pub format: String,
    pub version: u32,
    pub app_version: String,
    pub made_at: NaiveDateTime,
    pub household: BackupHousehold,
    pub people: Vec<BackupPerson>,
    pub chores: Vec<Chore>,
    pub fridge_and_house: Vec<Item>,
    pub shopping: Vec<ShoppingEntry>,
    #[serde(default)]
    pub notes: Vec<BackupNote>,
    #[serde(default)]
    pub changes: Vec<BackupChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupHousehold {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupPerson {
    pub id: String,
    pub name: String,
    pub role: Role,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupNote {
    pub person: String,
    pub agent: String,
    pub summary: String,
    pub transcript: String,
    pub posted_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupChange {
    pub person: String,
    pub agent: Option<String>,
    pub summary: String,
    pub happened_at: NaiveDateTime,
    pub undone_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupStatus {
    pub last_backup_at: Option<NaiveDateTime>,
    pub downloaded_by: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ListCounts {
    pub chores: usize,
    pub fridge_and_house: usize,
    pub shopping: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct RestoreSummary {
    pub from_household: String,
    pub made_at: NaiveDateTime,
    pub adds: ListCounts,
    pub already_here: ListCounts,
    pub people_not_here: Vec<String>,
    pub is_restored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpreadsheetList {
    Chores,
    FridgeAndHouse,
    Shopping,
}

pub struct DownloadedFile {
    pub file_name: String,
    pub content_type: &'static str,
    pub contents: String,
}

pub struct CurrentLists<'lists> {
    pub people: &'lists [Member],
    pub chores: &'lists [Chore],
    pub fridge_and_house: &'lists [Item],
    pub shopping: &'lists [ShoppingEntry],
}

pub struct RestorePlan {
    pub chores: Vec<ChoreDraft>,
    pub fridge_and_house: Vec<ItemDraft>,
    pub shopping: Vec<ShoppingDraft>,
    pub already_here: ListCounts,
    pub people_not_here: Vec<String>,
}
