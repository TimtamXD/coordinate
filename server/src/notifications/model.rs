use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reach {
    Banner,
    Quiet,
    InApp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Ping,
    Reminder,
    ChoreReminder,
    Test,
}

#[derive(Debug, Clone, Serialize)]
pub struct Notice {
    pub title: String,
    pub body: String,
    pub url: String,
    pub tag: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PingDraft {
    pub to: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Ping {
    pub id: String,
    pub from_member_id: String,
    pub from_name: String,
    pub to_member_id: String,
    pub to_name: String,
    pub message: String,
    pub sent_at: NaiveDateTime,
    pub read_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PingSent {
    pub ping: Ping,
    pub reached: Reach,
}

#[derive(Debug, Clone, Serialize)]
pub struct PingsView {
    pub for_you: Vec<Ping>,
    pub sent: Vec<Ping>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReminderDraft {
    #[serde(rename = "for")]
    pub for_member_id: Option<String>,
    pub message: String,
    pub at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Reminder {
    pub id: String,
    pub for_member_id: String,
    pub for_name: String,
    pub set_by_member_id: String,
    pub set_by_name: String,
    pub message: String,
    pub due_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotificationSettings {
    pub pings: bool,
    pub reminders: bool,
    pub quiet_overnight: bool,
    pub minutes_before_chores: u32,
    pub time_zone: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsChange {
    pub pings: Option<bool>,
    pub reminders: Option<bool>,
    pub quiet_overnight: Option<bool>,
    pub minutes_before_chores: Option<u32>,
    pub time_zone: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceKeys {
    pub p256dh: String,
    pub auth: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceRegistration {
    pub endpoint: String,
    pub keys: DeviceKeys,
    pub time_zone: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceToForget {
    pub endpoint: String,
}

#[derive(Debug, Clone)]
pub struct PushDevice {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PushKey {
    pub public_key: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TestSent {
    pub reached: Reach,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BannerReach {
    pub member_id: String,
    pub gets_banners: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InboxKind {
    Ping,
    Reminder,
    Chore,
}

#[derive(Debug, Clone, Serialize)]
pub struct InboxItem {
    pub kind: InboxKind,
    pub id: String,
    pub title: String,
    pub from_member_id: Option<String>,
    pub from_name: Option<String>,
    pub starts_at: Option<NaiveDateTime>,
    pub at: DateTime<Utc>,
    pub is_new: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Inbox {
    pub new_count: usize,
    pub items: Vec<InboxItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InboxSeen {
    pub up_to: Option<DateTime<Utc>>,
}
