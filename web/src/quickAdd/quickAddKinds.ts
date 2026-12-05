import type { ChoreDraft, ItemDraft, Place, ShoppingDraft } from "../api/household.types";
import type { QuickAddKind, QuickAddWords, TypedKind } from "./quickAdd.types";

export const QUICK_ADD_KINDS: QuickAddKind[] = ["chore", "item", "shopping", "ping"];

export const KIND_LABELS: Record<QuickAddKind, string> = { chore: "Chore", item: "Fridge item", shopping: "Shopping", ping: "Ping" };

export const QUICK_ADD_WORDS: Record<TypedKind, QuickAddWords> = {
  chore: {
    kindLabel: KIND_LABELS.chore,
    boxLabel: "Chore",
    placeholder: "Clean the shower",
    hint: "No time yet: it waits in Not planned yet on Chores.",
    nothingTyped: "Type the chore first.",
    added: (name) => `${name} is in Not planned yet on Chores.`,
  },
  item: {
    kindLabel: KIND_LABELS.item,
    boxLabel: "What",
    placeholder: "Greek yoghurt",
    hint: "Added as 1.",
    nothingTyped: "Type what to add first.",
    added: (name) => `${name} is in Fridge & house.`,
  },
  shopping: {
    kindLabel: KIND_LABELS.shopping,
    boxLabel: "What to buy",
    placeholder: "Dishwasher tablets",
    hint: "Goes on the shared shopping list for everyone.",
    nothingTyped: "Type what to buy first.",
    added: (name) => `${name} is on the shopping list.`,
  },
};

const KIND_FOR_PAGE: Record<string, QuickAddKind> = { "/chores": "chore", "/fridge": "item", "/people": "ping" };

export function kindToStartOn(path: string): QuickAddKind {
  return KIND_FOR_PAGE[path] ?? "shopping";
}

export function hasWords(typed: string): boolean {
  return typed.trim().length > 0;
}

export function choreDraftFor(title: string, assigneeId: string | null): ChoreDraft {
  return { title: title.trim(), assignee_id: assigneeId, cadence: "once", starts_at: null };
}

export function itemDraftFor(name: string, place: Place): ItemDraft {
  return { name: name.trim(), place, quantity: 1, unit: "", use_by: null, low_at: null };
}

export function shoppingDraftFor(name: string): ShoppingDraft {
  return { name: name.trim() };
}
