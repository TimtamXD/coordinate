use chrono::Duration;

use super::message::cleaned_feedback;
use super::model::{FeedbackDraft, SentFeedback};
use super::store::{StoredFeedback, delete_feedback, feedback_from, insert_feedback, sent_since};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

const DAILY_FEEDBACK_LIMIT: i64 = 20;

impl Household {
    pub async fn send_feedback(&self, actor: &Actor, draft: FeedbackDraft) -> HouseholdResult<()> {
        let message = cleaned_feedback(&draft.message)?;
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let sent_today = sent_since(&connection, &actor.member.id, now - Duration::days(1)).await?;
        if sent_today >= DAILY_FEEDBACK_LIMIT {
            return Err(HouseholdError::TooMany(
                "You've sent 20 pieces of feedback today. Please try again tomorrow.".into(),
            ));
        }
        let feedback = StoredFeedback {
            member_id: &actor.member.id,
            kind: draft.kind,
            message: &message,
            sent_at: now,
        };
        insert_feedback(&connection, feedback).await
    }

    pub async fn my_feedback(&self, actor: &Actor) -> HouseholdResult<Vec<SentFeedback>> {
        feedback_from(&*self.database.lock().await, &actor.member.id).await
    }

    pub async fn delete_my_feedback(
        &self,
        actor: &Actor,
        feedback_id: &str,
    ) -> HouseholdResult<()> {
        let deleted =
            delete_feedback(&*self.database.lock().await, &actor.member.id, feedback_id).await?;
        if deleted == 0 {
            return Err(HouseholdError::NotFound("That feedback".into()));
        }
        Ok(())
    }
}
