import type { Progress, Sticker } from "../../../src/api/games.types";

interface ProgressParts {
  stickers?: Sticker[];
  treat?: string;
  earnedAt?: string | null;
}

export function anEarnedSticker(key: string, title: string): Sticker {
  return { key, title, hint: `Earn ${title}`, earned_at: "2026-12-05T09:00:00" };
}

export function aProgress({ stickers = [], treat = "A treat of your choice", earnedAt = null }: ProgressParts): Progress {
  return {
    games_shown: true,
    streak: { days_in_a_row: 0, best: 0, this_week: [] },
    team_goal: { treat, goal_minutes: 120, minutes_done: 0, week_starts: "2026-11-30", earned_at: earnedAt },
    stickers,
  };
}
