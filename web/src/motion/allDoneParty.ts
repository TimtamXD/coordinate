const PARTY_KEY_PREFIX = "coordinate.all-done-party.";

export function claimTodaysParty(store: Storage, householdId: string, today: string): boolean {
  const key = PARTY_KEY_PREFIX + householdId;
  try {
    if (store.getItem(key) === today) return false;
    store.setItem(key, today);
  } catch {
    return true;
  }
  return true;
}
