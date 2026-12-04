import type { Chore } from "../api/household.types";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";

const CADENCE_WORDS: Record<string, string> = { once: "once", daily: "every day", weekly: "every week", fortnightly: "every 2 weeks", monthly: "every month" };

export function NotPlanned({ chores }: { chores: Chore[] }) {
  return (
    <Panel title="Not planned yet" tone="cream" count={chores.length}>
      {chores.length === 0 && <EmptyNote>Every chore has a time.</EmptyNote>}
      {chores.map((chore) => (
        <Row key={chore.id} end={CADENCE_WORDS[chore.cadence]}>{chore.title}</Row>
      ))}
    </Panel>
  );
}
