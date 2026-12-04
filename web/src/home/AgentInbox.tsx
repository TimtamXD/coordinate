import type { ConversationNote } from "../api/household.types";
import { clockTime } from "../time/formatting";
import { Chip } from "../ui/Chip";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";

const NOTES_SHOWN = 3;

export function AgentInbox({ notes }: { notes: ConversationNote[] }) {
  return (
    <Panel title="From your agents" tone="pink" count={notes.length}>
      {notes.length === 0 && <EmptyNote>When an agent hears you plan something, its note lands here. Connect one on People &amp; agents.</EmptyNote>}
      {notes.slice(0, NOTES_SHOWN).map((note) => (
        <article key={note.id} className="card">
          <div className="row-end">
            <Chip text={note.agent.slice(0, 1)} tone="pink" /> {note.agent}, for {note.member_name} · {clockTime(note.posted_at)}
          </div>
          <p className="quote">“{note.transcript}”</p>
          {note.summary && <div className="muted">{note.summary}</div>}
        </article>
      ))}
    </Panel>
  );
}
