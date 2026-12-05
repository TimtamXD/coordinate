use serde::{Deserialize, Serialize};

use crate::members::model::{Role, UnclaimedPerson};

#[derive(Debug, Clone, Serialize)]
pub struct HouseholdSummary {
    pub id: String,
    pub name: String,
    pub role: Role,
}

#[derive(Debug, Clone, Serialize)]
pub struct HouseholdName {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StartedHousehold {
    pub household: HouseholdName,
    pub join_code: String,
    pub join_code_expires_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewJoinCode {
    pub join_code: String,
    pub join_code_expires_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct JoinedHousehold {
    pub household: HouseholdName,
    pub unclaimed_people: Vec<UnclaimedPerson>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdNaming {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JoinRequest {
    pub code: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ClaimRequest {
    pub member_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HomeFromBeforeAccounts {
    pub name: String,
    pub people: Vec<UnclaimedPerson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerStatus {
    pub hosting: Hosting,
    pub tunnel: crate::members::model::TunnelStatus,
    pub home_from_before_accounts: Option<HomeFromBeforeAccounts>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Hosting {
    Home,
    Cloud,
}

pub struct HouseholdRow {
    pub id: String,
    pub name: String,
}

pub struct InviteRow {
    pub nonce: String,
    pub expires_at: String,
}

pub struct InvitedTo {
    pub household: HouseholdRow,
    pub invited_by: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InviteLink {
    pub token: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InvitePreview {
    pub household_name: String,
    pub invited_by: String,
    pub people: i64,
}
