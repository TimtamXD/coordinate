import { request } from "./client";
import type {
  ActivityEntry, Chore, ChoreDraft, ConversationNote, HomeStatus, Invitation, ItemDraft, ItemView, Member, MemberProfile, Place, ShoppingEntry,
} from "./household.types";

export const household = {
  status: () => request<HomeStatus>("GET", "/api/status"),
  setUp: (homeName: string, yourName: string) => request<Invitation>("POST", "/api/setup", { home_name: homeName, your_name: yourName }),
  members: () => request<Member[]>("GET", "/api/members"),
  me: () => request<MemberProfile>("GET", "/api/members/me"),
  invite: (name: string) => request<Invitation>("POST", "/api/members", { name }),
  newKey: () => request<Invitation>("POST", "/api/members/me/key"),
  chores: (from?: string, to?: string) => request<Chore[]>("GET", from && to ? `/api/chores?from=${from}&to=${to}` : "/api/chores"),
  addChore: (draft: ChoreDraft) => request<Chore>("POST", "/api/chores", draft),
  tickOff: (choreId: string) => request<Chore>("POST", `/api/chores/${choreId}/done`),
  items: (place?: Place) => request<ItemView[]>("GET", place ? `/api/items?place=${place}` : "/api/items"),
  itemsNeedingAttention: () => request<ItemView[]>("GET", "/api/items/attention"),
  addItem: (draft: ItemDraft) => request<ItemView>("POST", "/api/items", draft),
  changeAmount: (itemId: string, change: number) => request<ItemView>("POST", `/api/items/${itemId}/adjust`, { change }),
  shopping: () => request<ShoppingEntry[]>("GET", "/api/shopping"),
  activity: () => request<ActivityEntry[]>("GET", "/api/activity"),
  undo: (entryId: string) => request<ActivityEntry>("POST", `/api/activity/${entryId}/undo`),
  notes: () => request<ConversationNote[]>("GET", "/api/notes"),
};

export async function undoLatestChangeTo(recordId: string): Promise<void> {
  const entries = await household.activity();
  const latest = entries.find((entry) => entry.record_id === recordId && entry.undone_at === null);
  if (latest) await household.undo(latest.id);
}
