import { useState } from "react";
import type { TeamGoal } from "../api/games.types";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";
import { TeamGoalForm } from "./TeamGoalForm";

function GoalProgress({ goal }: { goal: TeamGoal }) {
  const extra = goal.minutes_done - goal.goal_minutes;
  return (
    <>
      <div className="team-goal-numbers">
        <strong>{goal.treat}</strong>
        <span className="mono">{Math.min(goal.minutes_done, goal.goal_minutes)} of {goal.goal_minutes} min{extra > 0 && ` · +${extra} min extra`}</span>
      </div>
      <meter className="share-meter team-goal-meter" aria-label="Team goal so far" min={0} max={goal.goal_minutes} value={Math.min(goal.minutes_done, goal.goal_minutes)} />
      <p className="muted">{goal.earned_at ? `You did it. Enjoy ${goal.treat}.` : "Every chore's minutes fill this together."}</p>
    </>
  );
}

export function TeamGoalPanel({ goal, onChanged }: { goal: TeamGoal; onChanged: () => void }) {
  const [isEditing, setIsEditing] = useState(false);
  const saved = () => {
    setIsEditing(false);
    onChanged();
  };
  const action = isEditing ? undefined : <Button onClick={() => setIsEditing(true)}>Change treat</Button>;
  return (
    <Panel title="Team goal this week" tone="blue" action={action}>
      {isEditing ? <TeamGoalForm goal={goal} onSaved={saved} onCancel={() => setIsEditing(false)} /> : <GoalProgress goal={goal} />}
    </Panel>
  );
}
