use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::activity::model::ActivityEntry;
use crate::chores::model::Chore;
use crate::inventory::model::ItemView;
use crate::members::model::Member;
use crate::notes::model::ConversationNote;
use crate::shopping::model::ShoppingEntry;

#[derive(Debug, Deserialize)]
pub struct TodayRequest {
    pub day: NaiveDate,
}

#[derive(Debug, Serialize)]
pub struct TodayOverview {
    pub members: Vec<Member>,
    pub chores: Vec<Chore>,
    pub attention: Vec<ItemView>,
    pub shopping: Vec<ShoppingEntry>,
    pub notes: Vec<ConversationNote>,
    pub activity: Vec<ActivityEntry>,
}
