use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct HouseholdAgent {
    pub name: String,
    pub given_name: String,
    pub avatar: String,
    pub person: String,
    pub member_id: String,
    pub is_mine: bool,
    pub connection_id: Option<String>,
    pub last_used_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AgentRename {
    pub agent: String,
    pub name: String,
}

pub struct AgentSighting {
    pub member_id: String,
    pub person: String,
    pub given_name: String,
    pub connection_id: Option<String>,
    pub last_used_at: Option<String>,
}

pub struct Nickname {
    pub member_id: String,
    pub agent_name: String,
    pub nickname: String,
}
