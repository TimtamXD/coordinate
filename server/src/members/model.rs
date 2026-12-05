use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Owner,
    Member,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub colour: String,
    pub avatar: String,
    pub role: Role,
    #[serde(skip_serializing)]
    pub household_id: String,
    #[serde(skip_serializing)]
    pub account_id: Option<String>,
    #[serde(skip_serializing)]
    pub agent_name: Option<String>,
    #[serde(skip_serializing)]
    pub calendar_version: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemberProfile {
    pub id: String,
    pub name: String,
    pub colour: String,
    pub role: Role,
    pub household_id: String,
    pub calendar_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewAgentKey {
    pub key: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UnclaimedPerson {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Dashboard,
    Agent,
}

#[derive(Debug, Clone)]
pub struct Actor {
    pub member: Member,
    pub agent: Option<String>,
    pub access: Access,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum TunnelStatus {
    #[default]
    Off,
    Opening,
    Ready {
        address: String,
    },
    Stopped,
}

pub struct NewMemberRow<'row> {
    pub household_id: &'row str,
    pub account_id: &'row str,
    pub name: &'row str,
    pub role: Role,
    pub joined_at: &'row str,
}
