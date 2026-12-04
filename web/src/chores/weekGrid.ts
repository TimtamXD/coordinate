import type { Chore, Member } from "../api/household.types";
import { weekDays } from "../time/formatting";
import type { PersonWeek, WeekGrid } from "./weekGrid.types";

const ANYONE = "Anyone";
const ANYONE_COLOUR = "#ebe8e1";

function personWeek(memberId: string | null, name: string, colour: string, days: string[], chores: Chore[]): PersonWeek {
  const theirs = chores.filter((chore) => chore.assignee_id === memberId);
  return {
    memberId,
    name,
    colour,
    days: days.map((date) => ({
      date,
      chores: theirs.filter((chore) => chore.starts_at?.startsWith(date)).sort((first, second) => (first.starts_at ?? "").localeCompare(second.starts_at ?? "")),
    })),
    total: { chores: theirs.length, minutes: theirs.reduce((sum, chore) => sum + chore.minutes, 0) },
  };
}

export function buildWeekGrid(chores: Chore[], members: Member[], monday: string): WeekGrid {
  const days = weekDays(monday);
  const planned = chores.filter((chore) => chore.starts_at !== null && days.some((day) => chore.starts_at?.startsWith(day)));
  const notPlanned = chores.filter((chore) => chore.starts_at === null);
  const rows = members.map((member) => personWeek(member.id, member.name, member.colour, days, planned));
  if (planned.some((chore) => chore.assignee_id === null)) {
    rows.push(personWeek(null, ANYONE, ANYONE_COLOUR, days, planned));
  }
  return { days, rows, notPlanned, isEmpty: planned.length === 0 && notPlanned.length === 0 };
}
