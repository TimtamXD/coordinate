import { household, undoLatestChangeTo } from "../api/household";
import type { Chore, Member } from "../api/household.types";
import { useHousehold } from "../app/householdContext";
import { claimTodaysParty } from "../motion/allDoneParty";
import { useCelebrations } from "../motion/CelebrationProvider";
import { PlaceLink } from "../navigation/PlaceLink";
import { clockTime, localToday } from "../time/formatting";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";
import { useToast } from "../ui/Toast";

const ROW_LEAVING_MILLISECONDS = 350;

interface TodaysChoresProps {
  chores: Chore[];
  members: Member[];
  onChange: () => void;
}

function rowOf(button: HTMLElement): HTMLElement | null {
  return button.closest(".row");
}

function moveFocusPast(button: HTMLElement) {
  const row = rowOf(button);
  const neighbour = row?.nextElementSibling ?? row?.previousElementSibling;
  const nextTick = neighbour?.querySelector<HTMLElement>(".tick-button");
  nextTick?.focus();
}

export function TodaysChores({ chores, members, onChange }: TodaysChoresProps) {
  const toast = useToast();
  const celebrations = useCelebrations();
  const { current } = useHousehold();
  const tickOff = async (chore: Chore, button: HTMLElement) => {
    await household.tickOff(chore.id);
    const finishesTheDay = chores.length === 1 && claimTodaysParty(window.localStorage, current.id, localToday());
    celebrations.celebrateTick(button);
    if (finishesTheDay) celebrations.throwParty(members);
    rowOf(button)?.classList.add("row-leaving");
    toast.show({ text: `Ticked off: ${chore.title}`, undo: async () => { celebrations.cancelParty(); await undoLatestChangeTo(chore.id); onChange(); } });
    setTimeout(() => {
      moveFocusPast(button);
      onChange();
    }, ROW_LEAVING_MILLISECONDS);
  };
  return (
    <Panel title="Today’s chores" tone="blue" count={chores.length} action={<PlaceLink path="/chores" className="muted">See the week</PlaceLink>}>
      {chores.length === 0 && <EmptyNote>No chores yet. Add one on the Chores page, or ask your agent: “Split the weekly chores between us.”</EmptyNote>}
      {chores.map((chore) => {
        const owner = members.find((member) => member.id === chore.assignee_id);
        return (
          <Row key={chore.id} end={<>{chore.starts_at && clockTime(chore.starts_at)} {owner && <Chip text={owner.name} tone={owner.colour} />}<Button className="tick-button" aria-label={`Tick off ${chore.title}`} onClick={(event) => tickOff(chore, event.currentTarget)}>✓</Button></>}>
            {chore.title}
          </Row>
        );
      })}
    </Panel>
  );
}
