use super::model::{ConversationNote, NoteDraft};
use super::store::{StoredNote, insert_note, recent_notes};
use crate::household::Household;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::HouseholdResult;

const UNNAMED_AGENT: &str = "An AI agent";
const RECENT_NOTES_LIMIT: i64 = 30;

impl Household {
    pub async fn post_note(&self, actor: &Actor, draft: NoteDraft) -> HouseholdResult<()> {
        let transcript = required_text(&draft.transcript, "The note needs the conversation text")?;
        let agent = draft
            .agent
            .or_else(|| actor.agent.clone())
            .unwrap_or_else(|| UNNAMED_AGENT.into());
        let note = StoredNote {
            household_id: &self.id,
            member_id: &actor.member.id,
            agent: &agent,
            transcript: &transcript,
            summary: draft.summary.trim(),
            posted_at: self.clock.now(),
        };
        insert_note(&*self.database.lock().await, note).await
    }

    pub async fn notes(&self) -> HouseholdResult<Vec<ConversationNote>> {
        self.newest_notes(RECENT_NOTES_LIMIT).await
    }

    pub async fn newest_notes(&self, limit: i64) -> HouseholdResult<Vec<ConversationNote>> {
        recent_notes(&*self.database.lock().await, &self.id, limit).await
    }
}
