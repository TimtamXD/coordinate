import { useState } from "react";
import { households } from "../api/account";
import type { StartedHousehold } from "../api/account.types";
import { AuthLayout } from "../account/AuthLayout";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { JoinCode } from "./JoinCode";

interface StartHouseholdProps {
  onBack: () => void;
  onOpen: (householdId: string) => void;
}

function ShareTheCode({ started, onOpen }: { started: StartedHousehold; onOpen: (householdId: string) => void }) {
  const name = started.household.name;
  return (
    <AuthLayout title={`${name} is ready`}>
      <p className="muted">Invite the people you live with. The invite has a link that fills in the code for them.</p>
      <JoinCode code={started.join_code} householdName={name} />
      <p className="muted">Works for 7 days. Make a new one any time from People & agents.</p>
      <Button isStrong onClick={() => onOpen(started.household.id)}>Go to {name}</Button>
    </AuthLayout>
  );
}

export function StartHousehold({ onBack, onOpen }: StartHouseholdProps) {
  const [started, setStarted] = useState<StartedHousehold | null>(null);
  const { submit, problem, isBusy } = useSubmit(async (form) => setStarted(await households.start(String(form.get("name")))));
  if (started) return <ShareTheCode started={started} onOpen={onOpen} />;
  return (
    <AuthLayout title="Name your household">
      <form className="form" onSubmit={submit}>
        <Field label="Household name" name="name" placeholder="Our place" required />
        <p className="muted">You can change it later.</p>
        <Button type="submit" isStrong disabled={isBusy}>Start household</Button>
        <Button onClick={onBack}>Back</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
    </AuthLayout>
  );
}
