use chrono::NaiveDate;

use super::model::TodayOverview;
use crate::chores::requests::DayRange;
use crate::household::Household;
use crate::platform::errors::HouseholdResult;

impl Household {
    // why: each Turso round trip is slow, so the Today page asks once and the parts load side by side
    pub async fn today(&self, day: NaiveDate) -> HouseholdResult<TodayOverview> {
        let just_today = DayRange {
            from: Some(day),
            to: Some(day),
        };
        let (members, chores, attention, shopping, notes, activity) = tokio::try_join!(
            self.members(),
            self.chores(just_today),
            self.items_needing_attention(),
            self.shopping_list(),
            self.notes(),
            self.activity(),
        )?;
        Ok(TodayOverview {
            members,
            chores,
            attention,
            shopping,
            notes,
            activity,
        })
    }
}
