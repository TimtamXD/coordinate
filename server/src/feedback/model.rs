use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackKind {
    Idea,
    Broken,
    Praise,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackDraft {
    pub kind: FeedbackKind,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SentFeedback {
    pub id: String,
    pub kind: FeedbackKind,
    pub message: String,
    pub sent_at: NaiveDateTime,
}
