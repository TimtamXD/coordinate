use chrono::{NaiveDate, NaiveDateTime};
use serde::Deserialize;

use super::model::Cadence;

#[derive(Debug, Clone, Deserialize)]
pub struct ChoreDraft {
    pub title: String,
    pub assignee_id: Option<String>,
    pub cadence: Option<Cadence>,
    pub minutes: Option<u32>,
    pub starts_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ChoreChanges {
    pub title: Option<String>,
    pub assignee_id: Option<String>,
    pub cadence: Option<Cadence>,
    pub minutes: Option<u32>,
    pub starts_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct DayRange {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}
