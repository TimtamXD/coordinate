use super::model::{Backup, BackupChange, BackupHousehold, BackupNote, BackupPerson, BackupStatus};
use super::store::{backup_status, record_backup};
use crate::chores::requests::DayRange;
use crate::household::Household;
use crate::households::management::require_owner;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

pub const BACKUP_FORMAT: &str = "coordinate-backup";
pub const BACKUP_VERSION: u32 = 1;
const HISTORY_KEPT_IN_A_BACKUP: i64 = 1000;
const LONGEST_FILE_NAME_PART: usize = 40;

pub fn backup_file_name(household_name: &str, backup: &Backup, extension: &str) -> String {
    let slug: String = household_name
        .to_lowercase()
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() {
                letter
            } else {
                '-'
            }
        })
        .collect();
    let words: Vec<&str> = slug.split('-').filter(|word| !word.is_empty()).collect();
    let joined = words.join("-");
    let short: String = joined.chars().take(LONGEST_FILE_NAME_PART).collect();
    let name = if short.is_empty() {
        "household".to_string()
    } else {
        short
    };
    format!(
        "coordinate-{name}-{}.{extension}",
        backup.made_at.format("%Y-%m-%d")
    )
}

impl Household {
    pub async fn download_backup(&self, actor: &Actor) -> HouseholdResult<Backup> {
        require_owner(actor)?;
        let backup = self.backup_of_everything().await?;
        record_backup(
            &*self.database.lock().await,
            &self.id,
            &actor.member.id,
            backup.made_at,
        )
        .await?;
        Ok(backup)
    }

    pub async fn backup_status(&self) -> HouseholdResult<BackupStatus> {
        backup_status(&*self.database.lock().await, &self.id).await
    }

    async fn backup_of_everything(&self) -> HouseholdResult<Backup> {
        let people = self
            .members()
            .await?
            .into_iter()
            .map(|member| BackupPerson {
                id: member.id,
                name: member.name,
                role: member.role,
            })
            .collect();
        Ok(Backup {
            format: BACKUP_FORMAT.into(),
            version: BACKUP_VERSION,
            app_version: env!("CARGO_PKG_VERSION").into(),
            made_at: self.clock.now(),
            household: BackupHousehold {
                name: self.name().await?,
            },
            people,
            chores: self.chores(DayRange::default()).await?,
            fridge_and_house: self.every_item().await?,
            shopping: self.shopping_list().await?,
            notes: self.notes_for_backup().await?,
            changes: self.changes_for_backup().await?,
        })
    }

    async fn notes_for_backup(&self) -> HouseholdResult<Vec<BackupNote>> {
        Ok(self
            .newest_notes(HISTORY_KEPT_IN_A_BACKUP)
            .await?
            .into_iter()
            .map(|note| BackupNote {
                person: note.member_name,
                agent: note.agent,
                summary: note.summary,
                transcript: note.transcript,
                posted_at: note.posted_at,
            })
            .collect())
    }

    async fn changes_for_backup(&self) -> HouseholdResult<Vec<BackupChange>> {
        Ok(self
            .newest_changes(HISTORY_KEPT_IN_A_BACKUP)
            .await?
            .into_iter()
            .map(|change| BackupChange {
                person: change.member_name,
                agent: change.agent,
                summary: change.summary,
                happened_at: change.happened_at,
                undone_at: change.undone_at,
            })
            .collect())
    }
}
