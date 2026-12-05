import type { WeekGrid } from "./weekGrid.types";
import type { ChoreDay } from "./choreDays.types";

export function choreDays(grid: WeekGrid): ChoreDay[] {
  return grid.days.map((date, dayIndex) => ({
    date,
    chores: grid.rows
      .flatMap((person) => person.days[dayIndex].chores.map((chore) => ({ chore, personName: person.name, colour: person.colour })))
      .sort((first, second) => (first.chore.starts_at ?? "").localeCompare(second.chore.starts_at ?? "")),
  }));
}
