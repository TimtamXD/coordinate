import type { Progress } from "../api/games.types";
import type { ProgressNews, SeenProgress } from "./progressNews.types";

function earnedKeys(progress: Progress): string[] {
  return progress.stickers.filter((sticker) => sticker.earned_at !== null).map((sticker) => sticker.key);
}

function stickerMessages(progress: Progress, seen: SeenProgress | null): string[] {
  const earned = earnedKeys(progress);
  if (seen === null) return earned.length > 0 ? [`Your sticker book has ${earned.length} stickers already`] : [];
  return progress.stickers
    .filter((sticker) => sticker.earned_at !== null && !seen.stickers.includes(sticker.key))
    .map((sticker) => `New sticker: ${sticker.title}`);
}

export function progressNews(progress: Progress, seen: SeenProgress | null): ProgressNews {
  const goal = progress.team_goal;
  const treatWeeks = seen?.treatWeeks ?? [];
  const isTreatNew = goal.earned_at !== null && !treatWeeks.includes(goal.week_starts);
  const treatMessage = isTreatNew ? [`You did it. Enjoy ${goal.treat}.`] : [];
  return {
    messages: [...treatMessage, ...stickerMessages(progress, seen)],
    isTreatNew,
    nextSeen: {
      stickers: earnedKeys(progress),
      treatWeeks: isTreatNew ? [...treatWeeks, goal.week_starts] : treatWeeks,
    },
  };
}
