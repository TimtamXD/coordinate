import { useEffect } from "react";
import { gamesApi } from "../api/games";
import type { Progress } from "../api/games.types";
import { useResource } from "../api/useResource";
import type { Resource } from "../api/useResource.types";

const GAMES_CHANGED = "coordinate:games-changed";

export function announceGamesChanged() {
  window.dispatchEvent(new Event(GAMES_CHANGED));
}

export function useProgress(reloadWhen = ""): Resource<Progress> {
  const progress = useResource(gamesApi.progress, reloadWhen);
  const { reload } = progress;
  useEffect(() => {
    window.addEventListener(GAMES_CHANGED, reload);
    return () => window.removeEventListener(GAMES_CHANGED, reload);
  }, [reload]);
  return progress;
}
