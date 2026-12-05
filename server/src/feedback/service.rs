use chrono::Duration;
use rusqlite::params;

use super::message::cleaned_feedback;
use super::model::{FeedbackDraft, FeedbackKind, SentFeedback};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;

const DAILY_FEEDBACK_LIMIT: i64 = 20;
fn stored_kind(kind: FeedbackKind) -> &'static str {
    match kind {
        FeedbackKind::Idea => "idea",
        FeedbackKind::Broken => "broken",
        FeedbackKind::Praise => "praise",
    }
}

fn kind_from_stored(stored: &str) -> FeedbackKind {
    match stored {
        "broken" => FeedbackKind::Broken,
        "praise" => FeedbackKind::Praise,
        _ => FeedbackKind::Idea,
    }
}

impl Household {
    pub fn send_feedback(&self, actor: &Actor, draft: FeedbackDraft) -> HouseholdResult<()> {
        let message = cleaned_feedback(&draft.message)?;
        let now = self.clock.now();
        let connection = self.database.lock();
        let sent_today: i64 = connection.query_row(
            "SELECT COUNT(*) FROM feedback WHERE member_id = ?1 AND sent_at > ?2",
            params![actor.member.id, now - Duration::days(1)],
            |row| row.get(0),
        )?;
        if sent_today >= DAILY_FEEDBACK_LIMIT {
            return Err(HouseholdError::TooMany(
                "You've sent 20 pieces of feedback today. Please try again tomorrow.".into(),
            ));
        }
        connection.execute(
            "INSERT INTO feedback (id, member_id, kind, message, sent_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![new_id(), actor.member.id, stored_kind(draft.kind), message, now],
        )?;
        Ok(())
    }

    pub fn my_feedback(&self, actor: &Actor) -> HouseholdResult<Vec<SentFeedback>> {
        let connection = self.database.lock();
        let mut query = connection.prepare(
            "SELECT id, kind, message, sent_at FROM feedback WHERE member_id = ?1 ORDER BY rowid DESC",
        )?;
        let feedback = query
            .query_map(params![actor.member.id], |row| {
                Ok(SentFeedback {
                    id: row.get(0)?,
                    kind: kind_from_stored(&row.get::<_, String>(1)?),
                    message: row.get(2)?,
                    sent_at: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(feedback)
    }

    pub fn delete_my_feedback(&self, actor: &Actor, feedback_id: &str) -> HouseholdResult<()> {
        let deleted = self.database.lock().execute(
            "DELETE FROM feedback WHERE id = ?1 AND member_id = ?2",
            params![feedback_id, actor.member.id],
        )?;
        if deleted == 0 {
            return Err(HouseholdError::NotFound("That feedback".into()));
        }
        Ok(())
    }
}
