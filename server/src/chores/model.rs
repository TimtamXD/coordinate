use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cadence {
    Once,
    Daily,
    Weekly,
    Fortnightly,
    Monthly,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chore {
    pub id: String,
    pub title: String,
    pub assignee_id: Option<String>,
    pub cadence: Cadence,
    pub minutes: u32,
    pub starts_at: Option<NaiveDateTime>,
    pub done_at: Option<NaiveDateTime>,
    pub created_by: String,
    #[serde(default)]
    pub first_starts_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FairShare {
    pub member_id: String,
    pub chores: u32,
    pub minutes: u32,
}
