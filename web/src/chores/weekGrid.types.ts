import type { Chore } from "../api/household.types";

export interface DayBox {
  date: string;
  chores: Chore[];
}

export interface PersonWeek {
  memberId: string | null;
  name: string;
  colour: string;
  days: DayBox[];
  total: { chores: number; minutes: number };
}

export interface WeekGrid {
  days: string[];
  rows: PersonWeek[];
  notPlanned: Chore[];
  isEmpty: boolean;
}
