use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};

use super::model::{DownloadedFile, SpreadsheetList};
use crate::chores::model::Chore;
use crate::chores::requests::DayRange;
use crate::household::Household;
use crate::households::management::require_owner;
use crate::inventory::model::Item;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::shopping::model::ShoppingEntry;

const CHORE_HEADINGS: &str = "Title,For,How often,Minutes,Next time,Last done";
const ITEM_HEADINGS: &str = "Name,Place,Amount,Unit,Use by,Running low at,Added by";
const SHOPPING_HEADINGS: &str = "Name,Added by,Bought at";
const STARTS_A_FORMULA: [char; 6] = ['=', '+', '-', '@', '\t', '\r'];
const NEEDS_QUOTES: [char; 4] = [',', '"', '\n', '\r'];
const LINE_END: &str = "\r\n";
const SPREADSHEET_TYPE: &str = "text/csv; charset=utf-8";

pub type NamesById = HashMap<String, String>;

pub fn list_called(name: &str) -> HouseholdResult<SpreadsheetList> {
    match name {
        "chores" => Ok(SpreadsheetList::Chores),
        "fridge-and-house" => Ok(SpreadsheetList::FridgeAndHouse),
        "shopping" => Ok(SpreadsheetList::Shopping),
        _ => Err(HouseholdError::NotFound(format!("A list called {name}"))),
    }
}

fn file_part(list: SpreadsheetList) -> &'static str {
    match list {
        SpreadsheetList::Chores => "chores",
        SpreadsheetList::FridgeAndHouse => "fridge-and-house",
        SpreadsheetList::Shopping => "shopping",
    }
}

pub fn safe_text_cell(text: &str) -> String {
    let guarded = if text.starts_with(STARTS_A_FORMULA) {
        format!("'{text}")
    } else {
        text.to_string()
    };
    if guarded.contains(NEEDS_QUOTES) {
        format!("\"{}\"", guarded.replace('"', "\"\""))
    } else {
        guarded
    }
}

fn stored_name(choice: impl serde::Serialize) -> String {
    serde_json::to_value(choice)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn number_cell(number: f64) -> String {
    format!("{number}")
}

fn time_cell(moment: Option<NaiveDateTime>) -> String {
    moment
        .map(|time| time.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

fn date_cell(day: Option<NaiveDate>) -> String {
    day.map(|date| date.to_string()).unwrap_or_default()
}

fn name_cell(names: &NamesById, member_id: Option<&str>) -> String {
    member_id
        .and_then(|id| names.get(id))
        .map(|name| safe_text_cell(name))
        .unwrap_or_default()
}

fn sheet(headings: &str, rows: Vec<Vec<String>>) -> String {
    let lines: Vec<String> = rows.into_iter().map(|cells| cells.join(",")).collect();
    let mut text = headings.to_string();
    for line in lines {
        text.push_str(LINE_END);
        text.push_str(&line);
    }
    text.push_str(LINE_END);
    text
}

pub fn chores_sheet(chores: &[Chore], names: &NamesById) -> String {
    let rows = chores
        .iter()
        .map(|chore| {
            vec![
                safe_text_cell(&chore.title),
                name_cell(names, chore.assignee_id.as_deref()),
                stored_name(chore.cadence),
                chore.minutes.to_string(),
                time_cell(chore.starts_at),
                time_cell(chore.done_at),
            ]
        })
        .collect();
    sheet(CHORE_HEADINGS, rows)
}

pub fn items_sheet(items: &[Item], names: &NamesById) -> String {
    let rows = items
        .iter()
        .map(|item| {
            vec![
                safe_text_cell(&item.name),
                stored_name(item.place),
                number_cell(item.quantity),
                safe_text_cell(&item.unit),
                date_cell(item.use_by),
                item.low_at.map(number_cell).unwrap_or_default(),
                name_cell(names, Some(&item.added_by)),
            ]
        })
        .collect();
    sheet(ITEM_HEADINGS, rows)
}

pub fn shopping_sheet(entries: &[ShoppingEntry], names: &NamesById) -> String {
    let rows = entries
        .iter()
        .map(|entry| {
            vec![
                safe_text_cell(&entry.name),
                name_cell(names, Some(&entry.added_by)),
                time_cell(entry.bought_at),
            ]
        })
        .collect();
    sheet(SHOPPING_HEADINGS, rows)
}

impl Household {
    pub async fn spreadsheet_file(
        &self,
        actor: &Actor,
        list: SpreadsheetList,
    ) -> HouseholdResult<DownloadedFile> {
        let contents = self.spreadsheet(actor, list).await?;
        let day = self.clock.now().format("%Y-%m-%d");
        Ok(DownloadedFile {
            file_name: format!("coordinate-{}-{day}.csv", file_part(list)),
            content_type: SPREADSHEET_TYPE,
            contents,
        })
    }

    pub async fn spreadsheet(
        &self,
        actor: &Actor,
        list: SpreadsheetList,
    ) -> HouseholdResult<String> {
        require_owner(actor)?;
        let names: NamesById = self
            .members()
            .await?
            .into_iter()
            .map(|member| (member.id, member.name))
            .collect();
        Ok(match list {
            SpreadsheetList::Chores => {
                chores_sheet(&self.chores(DayRange::default()).await?, &names)
            }
            SpreadsheetList::FridgeAndHouse => items_sheet(&self.every_item().await?, &names),
            SpreadsheetList::Shopping => shopping_sheet(&self.shopping_list().await?, &names),
        })
    }
}
