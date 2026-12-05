use std::sync::{Arc, Mutex};

use chrono::NaiveDateTime;
use serde::Serialize;

use crate::members::model::Actor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Request,
    ToolCall,
    Startup,
}

impl EventKind {
    pub fn stored_name(self) -> &'static str {
        match self {
            EventKind::Request => "request",
            EventKind::ToolCall => "tool_call",
            EventKind::Startup => "startup",
        }
    }

    pub fn from_stored_name(name: &str) -> Option<EventKind> {
        [EventKind::Request, EventKind::ToolCall, EventKind::Startup]
            .into_iter()
            .find(|kind| kind.stored_name() == name)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct WhoAsked {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub household_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
}

impl WhoAsked {
    pub fn acting_in(household_id: &str, actor: &Actor) -> WhoAsked {
        WhoAsked {
            household_id: Some(household_id.to_string()),
            member_id: Some(actor.member.id.clone()),
            agent: actor.agent.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct NewEvent {
    pub kind: EventKind,
    pub name: String,
    pub outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    pub duration_ms: u64,
    #[serde(flatten)]
    pub who_asked: WhoAsked,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoggedEvent {
    pub id: String,
    pub kind: EventKind,
    pub name: String,
    pub outcome: String,
    pub status: Option<u16>,
    pub duration_ms: u64,
    pub member_id: Option<String>,
    pub agent: Option<String>,
    pub happened_at: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProblemLabel(pub &'static str);

#[derive(Debug, Clone, Default)]
pub struct RequestAttribution(Arc<Mutex<WhoAsked>>);

impl RequestAttribution {
    pub fn record(&self, who_asked: WhoAsked) {
        *self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = who_asked;
    }

    pub fn who_asked(&self) -> WhoAsked {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}
