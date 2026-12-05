import type { Chore } from "../api/household.types";

export interface ChoreForSomeone {
  chore: Chore;
  personName: string;
  colour: string;
}

export interface ChoreDay {
  date: string;
  chores: ChoreForSomeone[];
}
