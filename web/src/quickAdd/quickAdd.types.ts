export type QuickAddKind = "chore" | "item" | "shopping" | "ping";

export type TypedKind = Exclude<QuickAddKind, "ping">;

export interface QuickAddWords {
  kindLabel: string;
  boxLabel: string;
  placeholder: string;
  hint: string;
  nothingTyped: string;
  added: (name: string) => string;
}

export interface JustAdded {
  text: string;
  recordId: string;
}

export interface QuickAddControls {
  isOpen: boolean;
  open: () => void;
  close: () => void;
  kind: QuickAddKind | null;
  chooseKind: (kind: QuickAddKind) => void;
  typed: string;
  setTyped: (typed: string) => void;
  changes: number;
  noteChange: () => void;
}
