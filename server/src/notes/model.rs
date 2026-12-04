use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct ConversationNote {
    pub id: String,
    pub member_id: String,
    pub member_name: String,
    pub agent: String,
    pub transcript: String,
    pub summary: String,
    pub posted_at: NaiveDateTime,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NoteDraft {
    pub agent: Option<String>,
    pub transcript: String,
    #[serde(default)]
    pub summary: String,
}
