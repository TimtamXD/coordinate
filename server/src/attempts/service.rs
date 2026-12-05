use libsql::Connection;

use super::limits::ATTEMPTS_KEPT_FOR;
use super::model::Subject;
use super::store::{attempts_since, forget_attempts, forget_attempts_before, record_attempt};
use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult};

impl Coordinate {
    fn subject_key(&self, subject: &Subject<'_>) -> String {
        self.secret
            .sign(&format!("{}|{}", subject.limit.purpose, subject.who))
    }

    pub(crate) async fn ensure_not_paused(
        &self,
        connection: &Connection,
        subjects: &[Subject<'_>],
        message: &str,
    ) -> HouseholdResult<()> {
        let now = self.clock.now();
        for subject in subjects {
            let window = attempts_since(
                connection,
                subject.limit.purpose,
                &self.subject_key(subject),
                now - subject.limit.within,
            )
            .await?;
            if window.count >= subject.limit.most {
                let free_again = window.oldest.unwrap_or(now) + subject.limit.within;
                return Err(HouseholdError::Paused {
                    message: message.to_string(),
                    retry_after_seconds: (free_again - now).num_seconds().max(1),
                });
            }
        }
        Ok(())
    }

    pub(crate) async fn claim_attempt(
        &self,
        connection: &Connection,
        subject: &Subject<'_>,
        message: &str,
    ) -> HouseholdResult<()> {
        let subjects = std::slice::from_ref(subject);
        self.ensure_not_paused(connection, subjects, message)
            .await?;
        self.note_attempts(connection, subjects).await
    }

    pub(crate) async fn note_attempts(
        &self,
        connection: &Connection,
        subjects: &[Subject<'_>],
    ) -> HouseholdResult<()> {
        let now = self.clock.now();
        forget_attempts_before(connection, now - ATTEMPTS_KEPT_FOR).await?;
        for subject in subjects {
            record_attempt(
                connection,
                subject.limit.purpose,
                &self.subject_key(subject),
                now,
            )
            .await?;
        }
        Ok(())
    }

    pub(crate) async fn forget_attempts(
        &self,
        connection: &Connection,
        subject: &Subject<'_>,
    ) -> HouseholdResult<()> {
        forget_attempts(
            connection,
            subject.limit.purpose,
            &self.subject_key(subject),
        )
        .await
    }
}
