use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Freshness {
    Expired,
    UseSoon,
    Fine,
    NoDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Fridge,
    Freezer,
    Pantry,
    House,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub place: Place,
    pub quantity: f64,
    pub unit: String,
    pub use_by: Option<NaiveDate>,
    pub low_at: Option<f64>,
    pub added_by: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemView {
    #[serde(flatten)]
    pub item: Item,
    pub freshness: Freshness,
    pub is_running_low: bool,
}
