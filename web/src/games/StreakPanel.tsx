import type { DayMark, Progress } from "../api/games.types";
import { dayLabel } from "../time/formatting";
import { Panel } from "../ui/Panel";

const MARK_NAMES: Record<DayMark, string> = {
  done: "Done",
  rest_day: "Rest day",
  nothing_due: "Nothing due",
  missed: "Missed",
  still_to_come: "Still to come",
};

function streakTitle(days: number): string {
  if (days === 0) return "Start a new streak today";
  return days === 1 ? "1 day in a row" : `${days} days in a row`;
}

export function StreakPanel({ progress }: { progress: Progress }) {
  const { streak } = progress;
  return (
    <Panel title="Household streak" tone="cream">
      <div className="streak-number" key={streak.days_in_a_row}>{streakTitle(streak.days_in_a_row)}</div>
      <ol className="streak-days" aria-label="This week">
        {streak.this_week.map((day) => (
          <li key={day.date} className={`streak-day streak-${day.mark}`} aria-label={`${dayLabel(day.date)}: ${MARK_NAMES[day.mark]}`} title={MARK_NAMES[day.mark]}>
            {dayLabel(day.date).slice(0, 1)}
          </li>
        ))}
      </ol>
      <div className="muted">Best: {streak.best} {streak.best === 1 ? "day" : "days"} · one free rest day each week</div>
    </Panel>
  );
}
