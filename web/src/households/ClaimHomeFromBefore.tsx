import { households } from "../api/account";
import type { HomeFromBeforeAccounts } from "../api/household.types";
import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

export function ClaimHomeFromBefore({ home, onOpen }: { home: HomeFromBeforeAccounts; onOpen: (householdId: string) => void }) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const claimed = await households.claimHomeFromBefore(String(form.get("person")));
    onOpen(claimed.household.id);
  });
  return (
    <section aria-label="Is this your home?" className="card">
      <strong>Is this your home?</strong>
      <p className="muted">This computer already has {home.name} with {home.people.map((person) => person.name).join(" and ")} from before accounts.</p>
      <form className="form" onSubmit={submit}>
        <fieldset className="choices">
          <legend>Which one is you?</legend>
          {home.people.map((person) => (
            <label key={person.id} className="check">
              <input type="radio" name="person" value={person.id} required /> {person.name}
            </label>
          ))}
        </fieldset>
        <Button type="submit" isStrong disabled={isBusy}>Claim {home.name}</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
    </section>
  );
}
