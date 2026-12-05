import { clockTime, dayLabel } from "../time/formatting";
import { toneClass } from "../ui/tones";
import type { WeekGrid } from "./weekGrid.types";

export function WeekTable({ grid, today }: { grid: WeekGrid; today: string }) {
  return (
    <div className="week only-wide">
      <div role="grid" aria-label="This week" className="week-grid">
        <div role="row" className="contents">
          <span role="columnheader" className="week-day" />
          {grid.days.map((day) => (
            <span role="columnheader" key={day} className={`week-day ${day === today ? "week-day-today" : ""}`}>{dayLabel(day)}</span>
          ))}
        </div>
        {grid.rows.map((row) => (
          <div role="row" key={row.name} className="contents">
            <span role="rowheader" className="week-person">{row.name}<div className="mono muted">{row.total.chores} · {row.total.minutes}m</div></span>
            {row.days.map((box) => (
              <span role="gridcell" key={box.date} className="week-box">
                {box.chores.map((chore) => (
                  <span key={chore.id} className={`week-chore ${toneClass(row.colour)}`}>{chore.title} {chore.starts_at && clockTime(chore.starts_at)}</span>
                ))}
              </span>
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}
