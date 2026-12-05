import { useState } from "react";
import { households } from "../api/account";
import type { Member } from "../api/household.types";
import { forgetHouseholdChoice } from "../session/householdChoice";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

interface LeaveHouseholdProps {
  householdName: string;
  me: Member | undefined;
  people: Member[];
  onGone: () => void;
  onMakeOwner: (person: Member) => void;
}

function HandOverFirst({ householdName, others, onMakeOwner, onCancel }: { householdName: string; others: Member[]; onMakeOwner: (person: Member) => void; onCancel: () => void }) {
  return (
    <Dialog title="Hand over first">
      <p>You're the only owner of {householdName}. Make someone else an owner, then you can leave.</p>
      <div className="toolbar">
        {others.map((person) => <Button key={person.id} onClick={() => onMakeOwner(person)}>Make {person.name} owner</Button>)}
        <Button onClick={onCancel}>Cancel</Button>
      </div>
    </Dialog>
  );
}

function DeleteHousehold({ householdName, onGone, onCancel }: { householdName: string; onGone: () => void; onCancel: () => void }) {
  const { submit, problem } = useSubmit(async (form) => {
    await households.deleteHousehold(String(form.get("name")));
    forgetHouseholdChoice();
    onGone();
  });
  return (
    <Dialog title={`Delete ${householdName}?`}>
      <p>You're the only person left. Deleting removes all its chores, fridge and notes for good.</p>
      <form className="form" onSubmit={submit}>
        <Field label={`Type ${householdName} to confirm`} name="name" autoComplete="off" required />
        <div className="toolbar">
          <Button type="submit" isStrong>Delete {householdName}</Button>
          <Button onClick={onCancel}>Cancel</Button>
        </div>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
    </Dialog>
  );
}

function ConfirmLeaving({ householdName, onGone, onCancel }: { householdName: string; onGone: () => void; onCancel: () => void }) {
  const leave = async () => {
    await households.leave();
    forgetHouseholdChoice();
    onGone();
  };
  return (
    <Dialog title={`Leave ${householdName}?`}>
      <p>You lose access straight away and your agent keys for {householdName} stop working. You can join again later with a new code.</p>
      <div className="toolbar">
        <Button isStrong onClick={leave}>Leave {householdName}</Button>
        <Button onClick={onCancel}>Cancel</Button>
      </div>
    </Dialog>
  );
}

export function LeaveHousehold({ householdName, me, people, onGone, onMakeOwner }: LeaveHouseholdProps) {
  const [isAsking, setIsAsking] = useState(false);
  const others = people.filter((person) => person.id !== me?.id);
  const isOnlyOwner = me?.role === "owner" && !others.some((person) => person.role === "owner");
  const cancel = () => setIsAsking(false);
  if (!isAsking) return <Button onClick={() => setIsAsking(true)}>Leave…</Button>;
  if (others.length === 0) return <DeleteHousehold householdName={householdName} onGone={onGone} onCancel={cancel} />;
  if (isOnlyOwner) return <HandOverFirst householdName={householdName} others={others} onMakeOwner={(person) => { onMakeOwner(person); cancel(); }} onCancel={cancel} />;
  return <ConfirmLeaving householdName={householdName} onGone={onGone} onCancel={cancel} />;
}
