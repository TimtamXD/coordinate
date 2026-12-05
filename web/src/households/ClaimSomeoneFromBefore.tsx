import { useState } from "react";
import { households } from "../api/account";
import type { UnclaimedPerson } from "../api/account.types";
import { chooseHousehold } from "../session/householdChoice";
import { Button } from "../ui/Button";
import { StatusNote } from "../ui/Note";

export function ClaimSomeoneFromBefore({ householdId, people }: { householdId: string; people: UnclaimedPerson[] }) {
  const [claimed, setClaimed] = useState<string | null>(null);
  if (people.length === 0) return null;
  if (claimed) return <StatusNote>You're {claimed} here, with their chores and changes.</StatusNote>;
  const claim = async (person: UnclaimedPerson) => {
    chooseHousehold(householdId);
    await households.claimPerson(person.id);
    setClaimed(person.name);
  };
  return (
    <section aria-label="Were you here before accounts?" className="card">
      <strong>Were you here before accounts?</strong>
      <p className="muted">Pick yourself to keep your chores and changes. Skip this if you're new.</p>
      <div className="toolbar">
        {people.map((person) => (
          <Button key={person.id} onClick={() => claim(person)}>I'm {person.name}</Button>
        ))}
      </div>
    </section>
  );
}
