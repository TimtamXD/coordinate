import { gamesApi } from "../api/games";
import type { TeamGoal } from "../api/games.types";
import { Field } from "../ui/Field";
import { FormActions } from "../ui/FormActions";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

interface TeamGoalFormProps {
  goal: TeamGoal;
  onSaved: () => void;
  onCancel: () => void;
}

export function TeamGoalForm({ goal, onSaved, onCancel }: TeamGoalFormProps) {
  const { submit, problem } = useSubmit(async (form) => {
    await gamesApi.setTeamGoal(String(form.get("treat")), Number(form.get("minutes")));
    onSaved();
  });
  return (
    <form aria-label="Team goal" className="team-goal-form" onSubmit={submit}>
      <Field label="Treat" name="treat" defaultValue={goal.treat} maxLength={40} required />
      <Field label="Goal in minutes a week" name="minutes" type="number" min={15} max={1200} defaultValue={goal.goal_minutes} required />
      <FormActions submitLabel="Save goal" onCancel={onCancel} />
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
