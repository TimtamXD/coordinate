import { useEffect } from "react";
import type { Progress } from "../api/games.types";
import { useHousehold } from "../app/householdContext";
import { useCelebrations } from "../motion/CelebrationProvider";
import { progressNews } from "./progressNews";
import { readSeenProgress, saveSeenProgress } from "./seenProgress";

export function useProgressNews(progress: Progress | null) {
  const { current } = useHousehold();
  const celebrations = useCelebrations();
  useEffect(() => {
    if (!progress?.games_shown) return;
    const seen = readSeenProgress(window.localStorage, current.id);
    const news = progressNews(progress, seen);
    saveSeenProgress(window.localStorage, current.id, news.nextSeen);
    if (news.messages.length === 0) return;
    celebrations.shareNews(news.messages.join(" · "));
    if (news.isTreatNew) {
      celebrations.sounds.play("party");
      celebrations.celebrateTick(null);
    } else if (seen !== null) {
      celebrations.sounds.play("chime");
    }
  }, [progress, current.id, celebrations]);
}
