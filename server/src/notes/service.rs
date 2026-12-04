use rusqlite::params;

use super::model::{ConversationNote, NoteDraft};
use crate::household::Household;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;

const RECENT_NOTES_LIMIT: i64 = 30;
const UNNAMED_AGENT: &str = "An AI agent";

impl Household {
    pub fn post_note(&self, actor: &Actor, draft: NoteDraft) -> HouseholdResult<()> {
        let transcript = required_text(&draft.transcript, "The note needs the conversation text")?;
        let agent = draft
            .agent
            .or_else(|| actor.agent.clone())
            .unwrap_or_else(|| UNNAMED_AGENT.into());
        self.database.lock().execute(
            "INSERT INTO notes (id, member_id, agent, transcript, summary, posted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![new_id(), actor.member.id, agent, transcript, draft.summary.trim(), self.clock.now()],
        )?;
        Ok(())
    }

    pub fn notes(&self) -> HouseholdResult<Vec<ConversationNote>> {
        let connection = self.database.lock();
        let mut query = connection.prepare(
            "SELECT notes.id, notes.member_id, members.name, notes.agent, notes.transcript, notes.summary, notes.posted_at FROM notes JOIN members ON members.id = notes.member_id ORDER BY notes.rowid DESC LIMIT ?1",
        )?;
        let notes = query
            .query_map(params![RECENT_NOTES_LIMIT], |row| {
                Ok(ConversationNote {
                    id: row.get(0)?,
                    member_id: row.get(1)?,
                    member_name: row.get(2)?,
                    agent: row.get(3)?,
                    transcript: row.get(4)?,
                    summary: row.get(5)?,
                    posted_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(notes)
    }
}
