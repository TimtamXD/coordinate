use chrono::NaiveDate;

use super::model::Freshness;

const USE_SOON_WITHIN_DAYS: i64 = 2;

pub fn freshness_on(use_by: Option<NaiveDate>, today: NaiveDate) -> Freshness {
    let Some(use_by) = use_by else {
        return Freshness::NoDate;
    };
    let days_left = (use_by - today).num_days();
    if days_left < 0 {
        Freshness::Expired
    } else if days_left <= USE_SOON_WITHIN_DAYS {
        Freshness::UseSoon
    } else {
        Freshness::Fine
    }
}

pub fn is_running_low(quantity: f64, low_at: Option<f64>) -> bool {
    low_at.is_some_and(|warning_level| quantity <= warning_level)
}
