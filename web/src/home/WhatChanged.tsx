import { household } from "../api/household";
import { ApiProblem } from "../api/problems";
import type { ActivityEntry } from "../api/household.types";
import { ActorAvatar } from "../avatars/ActorAvatar";
import { useNewArrivals } from "../motion/useNewArrivals";
import { clockTime } from "../time/formatting";
import { Button } from "../ui/Button";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";
import { useToast } from "../ui/Toast";

const CHANGES_SHOWN = 6;

function whoMadeIt(entry: ActivityEntry): string {
  return entry.agent ? `${entry.agent} for ${entry.member_name}` : entry.member_name;
}

export function WhatChanged({ activity, onChange }: { activity: ActivityEntry[]; onChange: () => void }) {
  const toast = useToast();
  const isNew = useNewArrivals(activity.map((entry) => entry.id));
  const undo = async (entry: ActivityEntry) => {
    try {
      await household.undo(entry.id);
      onChange();
    } catch (problem) {
      if (problem instanceof ApiProblem) toast.show({ text: problem.message });
    }
  };
  return (
    <Panel title="What changed" tone="plain" count={activity.length}>
      {activity.length === 0 && <EmptyNote>Every change, by a person or an agent, shows here with an undo.</EmptyNote>}
      {activity.slice(0, CHANGES_SHOWN).map((entry) => (
        <Row
          key={entry.id}
          end={<>{clockTime(entry.happened_at)}{entry.undone_at ? " · Undone" : <Button aria-label={`Undo ${entry.summary}`} onClick={() => undo(entry)}>Undo</Button>}</>}
        >
          <span className={entry.agent && isNew(entry.id) ? "row-who arrived" : "row-who"}><ActorAvatar actor={entry} /><span>{whoMadeIt(entry)}: {entry.summary}</span></span>
        </Row>
      ))}
    </Panel>
  );
}
