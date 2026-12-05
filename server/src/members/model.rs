use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub colour: String,
    #[serde(skip_serializing)]
    pub key: String,
    #[serde(skip_serializing)]
    pub calendar_token: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemberProfile {
    pub id: String,
    pub name: String,
    pub colour: String,
    pub calendar_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Invitation {
    pub member: Member,
    pub key: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HomeStatus {
    pub is_set_up: bool,
    pub home_name: Option<String>,
    pub tunnel: TunnelStatus,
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

#[derive(Debug, Clone, Deserialize)]
pub struct HomeSetup {
    pub home_name: String,
    pub your_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewMember {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Actor {
    pub member: Member,
    pub agent: Option<String>,
}
