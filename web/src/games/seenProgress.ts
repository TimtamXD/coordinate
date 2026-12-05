import type { SeenProgress } from "./progressNews.types";

const SEEN_KEY_PREFIX = "coordinate.games-seen.";

export function readSeenProgress(store: Storage, householdId: string): SeenProgress | null {
  try {
    const saved = store.getItem(SEEN_KEY_PREFIX + householdId);
    return saved ? (JSON.parse(saved) as SeenProgress) : null;
  } catch {
    return null;
  }
}

export function saveSeenProgress(store: Storage, householdId: string, seen: SeenProgress) {
  try {
    store.setItem(SEEN_KEY_PREFIX + householdId, JSON.stringify(seen));
  } catch {
    return;
  }
}
