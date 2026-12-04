import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { localToday } from "../time/formatting";
import type { HomeData, LoadedHome } from "./home.types";

async function loadHome(today: string): Promise<LoadedHome> {
  const [members, chores, attention, shopping, notes, activity] = await Promise.all([
    household.members(),
    household.chores(today, today),
    household.itemsNeedingAttention(),
    household.shopping(),
    household.notes(),
    household.activity(),
  ]);
  const todaysChores = chores.filter((chore) => chore.starts_at !== null && chore.done_at === null);
  return { members, todaysChores, attention, shopping, notes, activity };
}

export function useHomeData(): HomeData {
  const today = localToday();
  const loaded = useResource(() => loadHome(today), today);
  return { today, loaded: loaded.value, isLoading: loaded.isLoading, reload: loaded.reload };
}
