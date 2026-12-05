use serde::{Deserialize, Serialize};

use crate::households::model::HouseholdSummary;

#[derive(Debug, Clone)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct StoredAccount {
    pub account: Account,
    pub password_hash: String,
    pub recovery_hash: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SignUp {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SignIn {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasswordReset {
    pub email: String,
    pub recovery_code: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasswordChange {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AccountDeletion {
    pub password: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecoveryCode {
    pub recovery_code: String,
}

pub struct SignedInSession {
    pub token: String,
    pub recovery_code: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountOverview {
    pub name: String,
    pub email: String,
    pub households: Vec<HouseholdSummary>,
    pub signed_in_devices: i64,
}

pub struct NewAccountRow<'row> {
    pub id: &'row str,
    pub email: &'row str,
    pub name: &'row str,
    pub password_hash: &'row str,
    pub recovery_hash: &'row str,
    pub created_at: &'row str,
}
