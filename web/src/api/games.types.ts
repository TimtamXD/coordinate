export type DayMark = "done" | "rest_day" | "nothing_due" | "missed" | "still_to_come";

export interface WeekDay {
  date: string;
  mark: DayMark;
}

export interface Streak {
  days_in_a_row: number;
  best: number;
  this_week: WeekDay[];
}

export interface TeamGoal {
  treat: string;
  goal_minutes: number;
  minutes_done: number;
  week_starts: string;
  earned_at: string | null;
}

export interface Sticker {
  key: string;
  title: string;
  hint: string;
  earned_at: string | null;
}

export interface Progress {
  games_shown: boolean;
  streak: Streak;
  team_goal: TeamGoal;
  stickers: Sticker[];
}
