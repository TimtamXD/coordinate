import { agents } from "../api/agents";
import type { HouseholdAgent } from "../api/agents.types";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

interface RenameAgentProps {
  agent: HouseholdAgent;
  onDone: () => void;
  onCancel: () => void;
}

export function RenameAgent({ agent, onDone, onCancel }: RenameAgentProps) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await agents.rename(agent.given_name, String(form.get("name")));
    onDone();
  });
  return (
    <form className="toolbar" onSubmit={submit}>
      <Field label={`New name for ${agent.name}`} name="name" defaultValue={agent.name} maxLength={60} autoFocus />
      <Button type="submit" isStrong disabled={isBusy}>Save</Button>
      <Button onClick={onCancel}>Cancel</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
