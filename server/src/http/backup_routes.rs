use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::backup::export::backup_file_name;
use crate::backup::model::{BackupStatus, RestoreSummary};
use crate::backup::reading::{LARGEST_BACKUP_BYTES, backup_from_bytes};
use crate::backup::restore::RestoreStep;
use crate::backup::spreadsheet::list_called;
use crate::coordinate::Coordinate;
use crate::households::management::require_owner;
use crate::members::access::HouseholdAccess;

const BACKUP_TYPE: &str = "application/json";
const BYTE_ORDER_MARK_FOR_EXCEL: &str = "\u{feff}";

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/backup", get(download))
        .route("/api/backup/status", get(status))
        .route("/api/backup/spreadsheet/{list}", get(spreadsheet))
        .route("/api/backup/restore/preview", post(preview))
        .route("/api/backup/restore", post(restore))
        .layer(DefaultBodyLimit::max(LARGEST_BACKUP_BYTES))
}

fn as_attachment(
    content_type: &'static str,
    file_name: String,
    contents: String,
) -> impl IntoResponse {
    (
        [
            (CONTENT_TYPE, content_type.to_string()),
            (
                CONTENT_DISPOSITION,
                format!("attachment; filename=\"{file_name}\""),
            ),
            (CACHE_CONTROL, "no-store".to_string()),
        ],
        contents,
    )
}

async fn download(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> Result<impl IntoResponse, ApiError> {
    let backup = household.download_backup(&actor).await?;
    let file_name = backup_file_name(&backup.household.name, &backup, "json");
    let contents = serde_json::to_string_pretty(&backup)
        .map_err(crate::platform::errors::HouseholdError::from)?;
    Ok(as_attachment(BACKUP_TYPE, file_name, contents))
}

async fn status(InHousehold(access): InHousehold) -> ApiResult<BackupStatus> {
    Ok(Json(access.household.backup_status().await?))
}

async fn spreadsheet(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(list_name): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let list = list_called(&list_name)?;
    let sheet = household.spreadsheet_file(&actor, list).await?;
    Ok(as_attachment(
        sheet.content_type,
        sheet.file_name,
        format!("{BYTE_ORDER_MARK_FOR_EXCEL}{}", sheet.contents),
    ))
}

async fn restore_step(
    HouseholdAccess { household, actor }: HouseholdAccess,
    file: Bytes,
    step: RestoreStep,
) -> ApiResult<RestoreSummary> {
    require_owner(&actor)?;
    let backup = backup_from_bytes(&file)?;
    Ok(Json(household.restore_backup(&actor, &backup, step).await?))
}

async fn preview(InHousehold(access): InHousehold, file: Bytes) -> ApiResult<RestoreSummary> {
    restore_step(access, file, RestoreStep::Preview).await
}

async fn restore(InHousehold(access): InHousehold, file: Bytes) -> ApiResult<RestoreSummary> {
    restore_step(access, file, RestoreStep::Restore).await
}
