use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::ConversationNote;
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::{fetch_all, stored_time, time_column};

const RECENT_NOTES_LIMIT: i64 = 30;

pub struct StoredNote<'note> {
    pub household_id: &'note str,
    pub member_id: &'note str,
    pub agent: &'note str,
    pub transcript: &'note str,
    pub summary: &'note str,
    pub posted_at: NaiveDateTime,
}

fn note_from_row(row: &Row) -> HouseholdResult<ConversationNote> {
    Ok(ConversationNote {
        id: row.get(0)?,
        member_id: row.get(1)?,
        member_name: row.get(2)?,
        agent: row.get(3)?,
        transcript: row.get(4)?,
        summary: row.get(5)?,
        posted_at: time_column(row, 6)?,
    })
}

pub async fn insert_note(connection: &Connection, note: StoredNote<'_>) -> HouseholdResult<()> {
    connection.execute(
        "INSERT INTO notes (id, household_id, member_id, agent, transcript, summary, posted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![new_id(), note.household_id, note.member_id, note.agent, note.transcript, note.summary, stored_time(note.posted_at)],
    ).await?;
    Ok(())
}

pub async fn recent_notes(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<ConversationNote>> {
    fetch_all(
        connection,
        "SELECT notes.id, notes.member_id, members.name, notes.agent, notes.transcript, notes.summary, notes.posted_at FROM notes JOIN members ON members.id = notes.member_id WHERE notes.household_id = ?2 ORDER BY notes.rowid DESC LIMIT ?1",
        params![RECENT_NOTES_LIMIT, household_id],
        note_from_row,
    )
    .await
}
