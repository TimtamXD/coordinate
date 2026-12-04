import { household, undoLatestChangeTo } from "../api/household";
import type { Chore, Member } from "../api/household.types";
import { PlaceLink } from "../navigation/PlaceLink";
import { clockTime } from "../time/formatting";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";
import { useToast } from "../ui/Toast";

interface TodaysChoresProps {
  chores: Chore[];
  members: Member[];
  onChange: () => void;
}

export function TodaysChores({ chores, members, onChange }: TodaysChoresProps) {
  const toast = useToast();
  const tickOff = async (chore: Chore) => {
    await household.tickOff(chore.id);
    onChange();
    toast.show({ text: `Ticked off: ${chore.title}`, undo: async () => { await undoLatestChangeTo(chore.id); onChange(); } });
  };
  return (
    <Panel title="Today’s chores" tone="blue" count={chores.length} action={<PlaceLink path="/chores" className="muted">See the week</PlaceLink>}>
      {chores.length === 0 && <EmptyNote>No chores yet. Add one on the Chores page, or ask your agent: “Split the weekly chores between us.”</EmptyNote>}
      {chores.map((chore) => {
        const owner = members.find((member) => member.id === chore.assignee_id);
        return (
          <Row key={chore.id} end={<>{chore.starts_at && clockTime(chore.starts_at)} {owner && <Chip text={owner.name} tone={owner.colour} />}<Button aria-label={`Tick off ${chore.title}`} onClick={() => tickOff(chore)}>✓</Button></>}>
            {chore.title}
          </Row>
        );
      })}
    </Panel>
  );
}
