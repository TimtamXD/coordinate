use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct AvatarChoices {
    pub people: Vec<String>,
    pub agents: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentLook {
    pub name: String,
    pub avatar: String,
}

#[derive(Debug, Deserialize)]
pub struct AvatarPick {
    pub avatar: String,
}
