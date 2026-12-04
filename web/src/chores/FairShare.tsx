import { Panel } from "../ui/Panel";
import type { WeekGrid } from "./weekGrid.types";

export function FairShare({ grid }: { grid: WeekGrid }) {
  const weekMinutes = grid.rows.reduce((sum, row) => sum + row.total.minutes, 0);
  return (
    <Panel title="Fair share this week" tone="blue">
      {grid.rows.map((row) => (
        <label key={row.name} className="field">
          <span className="row-end">{row.name}: {row.total.chores} chores · {row.total.minutes} minutes</span>
          <meter className="share-meter" min={0} max={Math.max(weekMinutes, 1)} value={row.total.minutes} />
        </label>
      ))}
      <p className="muted">Every planned chore also lands in each person’s own calendar app.</p>
    </Panel>
  );
}
