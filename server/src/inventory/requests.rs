use chrono::NaiveDate;
use serde::Deserialize;

use super::model::Place;

#[derive(Debug, Clone, Deserialize)]
pub struct ItemDraft {
    pub name: String,
    pub place: Place,
    #[serde(default = "one")]
    pub quantity: f64,
    #[serde(default)]
    pub unit: String,
    pub use_by: Option<NaiveDate>,
    pub low_at: Option<f64>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct AmountChange {
    pub change: f64,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct PlaceFilter {
    pub place: Option<Place>,
}

fn one() -> f64 {
    1.0
}
