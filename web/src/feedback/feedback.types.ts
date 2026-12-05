import type { Tone } from "../ui/ui.types";

export type FeedbackKind = "idea" | "broken" | "praise";

export interface FeedbackKindChoice {
  value: FeedbackKind;
  label: string;
  tone: Tone;
}

export interface FeedbackDraft {
  kind: FeedbackKind;
  message: string;
}

export interface SentFeedback {
  id: string;
  kind: FeedbackKind;
  message: string;
  sent_at: string;
}
