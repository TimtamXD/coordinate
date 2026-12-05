import { useState } from "react";
import { households } from "../api/account";
import type { JoinedHousehold } from "../api/account.types";
import { AuthLayout } from "../account/AuthLayout";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { ClaimSomeoneFromBefore } from "./ClaimSomeoneFromBefore";

interface JoinHouseholdProps {
  onBack: () => void;
  onOpen: (householdId: string) => void;
}

function Joined({ joined, onOpen }: { joined: JoinedHousehold; onOpen: (householdId: string) => void }) {
  const { id, name } = joined.household;
  return (
    <AuthLayout title={`You're in ${name}`}>
      <p className="muted">You can now share chores, the fridge and the shopping list with everyone in {name}.</p>
      <ClaimSomeoneFromBefore householdId={id} people={joined.unclaimed_people} />
      <Button isStrong onClick={() => onOpen(id)}>Go to {name}</Button>
    </AuthLayout>
  );
}

export function JoinHousehold({ onBack, onOpen }: JoinHouseholdProps) {
  const [joined, setJoined] = useState<JoinedHousehold | null>(null);
  const { submit, problem, isBusy } = useSubmit(async (form) => setJoined(await households.join(String(form.get("code")))));
  if (joined) return <Joined joined={joined} onOpen={onOpen} />;
  return (
    <AuthLayout title="Join a household">
      <form className="form" onSubmit={submit}>
        <Field label="8-digit code" name="code" inputMode="numeric" autoComplete="off" required />
        <p className="muted">Spaces don't matter.</p>
        <Button type="submit" isStrong disabled={isBusy}>Join</Button>
        <Button onClick={onBack}>Back</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
    </AuthLayout>
  );
}
