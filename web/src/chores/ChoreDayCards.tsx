import { clockTime, dayLabel } from "../time/formatting";
import { Chip } from "../ui/Chip";
import { choreDays } from "./choreDays";
import type { ChoreDay } from "./choreDays.types";
import type { WeekGrid } from "./weekGrid.types";

const MOST_DOTS = 3;

function dayName(day: ChoreDay, today: string): string {
  return day.date === today ? `${dayLabel(day.date)} · today` : dayLabel(day.date);
}

function WeekStrip({ days, today }: { days: ChoreDay[]; today: string }) {
  return (
    <nav aria-label="Days this week" className="week-strip">
      {days.map((day) => (
        <a key={day.date} href={`#day-${day.date}`} className="week-strip-day" aria-current={day.date === today ? "date" : undefined}>
          <span>{dayLabel(day.date)}</span>
          <span className="week-strip-dots" aria-hidden="true">{"•".repeat(Math.min(day.chores.length, MOST_DOTS))}</span>
        </a>
      ))}
    </nav>
  );
}

function DayCard({ day, today }: { day: ChoreDay; today: string }) {
  return (
    <section id={`day-${day.date}`} aria-label={dayName(day, today)} className={`day-card ${day.date === today ? "day-card-today" : ""}`}>
      <h2 className="panel-title">{dayName(day, today)} <span className="mono muted">{day.chores.length}</span></h2>
      {day.chores.length === 0 && <div className="muted">Nothing planned</div>}
      {day.chores.map(({ chore, personName, colour }) => (
        <div key={chore.id} className="row">
          <span>{chore.title} <Chip text={personName} tone={colour} /></span>
          <span className="row-end">{chore.starts_at && clockTime(chore.starts_at)} · {chore.minutes} min</span>
        </div>
      ))}
    </section>
  );
}

export function ChoreDayCards({ grid, today }: { grid: WeekGrid; today: string }) {
  const days = choreDays(grid);
  return (
    <div className="only-phone day-cards">
      <WeekStrip days={days} today={today} />
      {days.map((day) => <DayCard key={day.date} day={day} today={today} />)}
    </div>
  );
}
