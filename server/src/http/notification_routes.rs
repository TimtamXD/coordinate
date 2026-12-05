use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::notifications::model::{
    BannerReach, DeviceRegistration, DeviceToForget, Inbox, InboxSeen, NotificationSettings,
    PingDraft, PingSent, PingsView, PushKey, Reminder, ReminderDraft, SettingsChange, TestSent,
};
use crate::platform::errors::HouseholdError;

const BAD_SEEN_BODY: &str = "Send up_to as a time, or nothing.";
const LARGEST_NOTIFICATION_REQUEST_BYTES: usize = 8 * 1024;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/pings", get(pings).post(ping))
        .route("/api/pings/{ping_id}/read", post(mark_read))
        .route("/api/notifications/inbox", get(inbox))
        .route("/api/notifications/inbox/seen", post(mark_inbox_seen))
        .route("/api/reminders", get(reminders).post(set_reminder))
        .route("/api/reminders/send-due", get(send_due))
        .route("/api/reminders/{reminder_id}", delete(cancel_reminder))
        .route(
            "/api/reminders/{reminder_id}/restore",
            post(restore_reminder),
        )
        .route(
            "/api/notifications/settings",
            get(settings).put(change_settings),
        )
        .route("/api/notifications/push-key", get(push_key))
        .route("/api/notifications/people", get(banner_reach))
        .route("/api/notifications/devices", post(turn_on))
        .route("/api/notifications/devices/forget", post(turn_off))
        .route("/api/notifications/devices/test", post(test))
        .layer(DefaultBodyLimit::max(LARGEST_NOTIFICATION_REQUEST_BYTES))
}

async fn pings(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<PingsView> {
    Ok(Json(household.pings(&actor).await?))
}

async fn ping(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<PingDraft>,
) -> Result<(StatusCode, Json<PingSent>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.ping(&actor, draft).await?),
    ))
}

async fn mark_read(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(ping_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.mark_ping_read(&actor, &ping_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn inbox(InHousehold(HouseholdAccess { household, actor }): InHousehold) -> ApiResult<Inbox> {
    Ok(Json(household.inbox(&actor).await?))
}

async fn mark_inbox_seen(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let seen: InboxSeen = if body.is_empty() {
        InboxSeen::default()
    } else {
        match serde_json::from_slice(&body) {
            Ok(seen) => seen,
            Err(_) => return Err(HouseholdError::Invalid(BAD_SEEN_BODY.into()).into()),
        }
    };
    household.mark_inbox_seen(&actor, seen).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reminders(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<Vec<Reminder>> {
    Ok(Json(household.upcoming_reminders(&actor).await?))
}

async fn set_reminder(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<ReminderDraft>,
) -> Result<(StatusCode, Json<Reminder>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.set_reminder(&actor, draft).await?),
    ))
}

async fn cancel_reminder(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(reminder_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.cancel_reminder(&actor, &reminder_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn restore_reminder(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(reminder_id): Path<String>,
) -> ApiResult<Reminder> {
    Ok(Json(
        household.restore_reminder(&actor, &reminder_id).await?,
    ))
}

async fn send_due(State(coordinate): State<Coordinate>) -> Result<StatusCode, ApiError> {
    coordinate.send_due_reminders().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn settings(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<NotificationSettings> {
    Ok(Json(household.notification_settings(&actor).await?))
}

async fn change_settings(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(change): Json<SettingsChange>,
) -> ApiResult<NotificationSettings> {
    Ok(Json(
        household
            .change_notification_settings(&actor, change)
            .await?,
    ))
}

async fn push_key(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<PushKey> {
    Ok(Json(household.push_key()))
}

async fn banner_reach(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<BannerReach>> {
    Ok(Json(household.banner_reach().await?))
}

async fn turn_on(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(device): Json<DeviceRegistration>,
) -> Result<StatusCode, ApiError> {
    household.turn_on_banners(&actor, device).await?;
    Ok(StatusCode::CREATED)
}

async fn turn_off(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(device): Json<DeviceToForget>,
) -> Result<StatusCode, ApiError> {
    household.turn_off_banners(&actor, device).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn test(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<TestSent> {
    Ok(Json(household.send_test_banner(&actor).await?))
}
