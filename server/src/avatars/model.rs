use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AvatarChoices {
    pub people: Vec<String>,
    pub agents: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AvatarPick {
    pub avatar: String,
}

#[derive(Debug, Deserialize)]
pub struct AgentAvatarPick {
    pub agent: String,
    pub avatar: String,
}

pub struct ChosenAgentAvatar {
    pub member_id: String,
    pub agent_name: String,
    pub avatar: String,
}
