import { useState, type KeyboardEvent } from "react";
import { household } from "../api/household";
import type { Member } from "../api/household.types";
import { useResource } from "../api/useResource";
import { PingSheet } from "../notifications/PingSheet";
import { Button } from "../ui/Button";
import { KIND_LABELS, kindToStartOn, QUICK_ADD_KINDS } from "./quickAddKinds";
import { PingSomeoneChoice } from "./PingSomeoneChoice";
import { useQuickAdd } from "./QuickAddProvider";
import { TypedQuickAdd } from "./TypedQuickAdd";

async function loadPeople() {
  const [people, me] = await Promise.all([household.members(), household.me()]);
  return { people, myId: me.id };
}

export function QuickAddSheet({ currentPath }: { currentPath: string }) {
  const quickAdd = useQuickAdd();
  const people = useResource(loadPeople);
  const [pingTarget, setPingTarget] = useState<Member | null>(null);
  const kind = quickAdd.kind ?? kindToStartOn(currentPath);
  const everyone = people.value?.people ?? [];
  const closeOnEscape = (event: KeyboardEvent) => {
    if (event.key === "Escape") quickAdd.close();
  };
  if (pingTarget) return <PingSheet target={{ person: pingTarget, isYou: false }} onClose={quickAdd.close} />;
  return (
    <>
      <button type="button" className="sheet-backdrop sheet-dim" aria-hidden="true" tabIndex={-1} onClick={quickAdd.close} />
      <section role="dialog" aria-label="Add something" className="ping-sheet quick-add-sheet" onKeyDown={closeOnEscape}>
        <h2 className="sheet-title">Add something</h2>
        <div role="group" aria-label="What kind" className="quick-add-kinds">
          {QUICK_ADD_KINDS.map((option) => (
            <Button key={option} className={`quick-add-kind quick-add-kind-${option}`} aria-pressed={option === kind} onClick={() => quickAdd.chooseKind(option)}>
              {KIND_LABELS[option]}
            </Button>
          ))}
        </div>
        {kind === "ping" ? (
          <PingSomeoneChoice others={everyone.filter((person) => person.id !== people.value?.myId)} onPick={setPingTarget} />
        ) : (
          <TypedQuickAdd key={kind} kind={kind} people={everyone} myId={people.value?.myId} />
        )}
      </section>
    </>
  );
}
