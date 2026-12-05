import { clockTime } from "../time/formatting";
import type { FeedbackKind, FeedbackKindChoice } from "./feedback.types";

export const LONGEST_FEEDBACK_CHARACTERS = 2000;
const COUNTDOWN_STARTS_AT = 100;

export const FEEDBACK_KINDS: FeedbackKindChoice[] = [
  { value: "idea", label: "Idea", tone: "butter" },
  { value: "broken", label: "Something’s broken", tone: "salmon" },
  { value: "praise", label: "Praise", tone: "sky" },
];

export function feedbackKindChoice(kind: FeedbackKind): FeedbackKindChoice {
  return FEEDBACK_KINDS.find((choice) => choice.value === kind) ?? FEEDBACK_KINDS[0];
}

export function feedbackKindLabel(kind: FeedbackKind): string {
  return feedbackKindChoice(kind).label;
}

export function charactersLeftNote(length: number): string | null {
  const charactersLeft = Math.max(0, LONGEST_FEEDBACK_CHARACTERS - length);
  if (charactersLeft > COUNTDOWN_STARTS_AT) return null;
  if (charactersLeft === 0) return "No characters left";
  return `${charactersLeft} ${charactersLeft === 1 ? "character" : "characters"} left`;
}

export function sentAtLabel(moment: string): string {
  const date = new Date(`${moment.slice(0, 10)}T00:00:00Z`);
  const day = date.toLocaleDateString("en-AU", { weekday: "short", day: "numeric", month: "short", timeZone: "UTC" });
  return `${day.replace(",", "")}, ${clockTime(moment)}`;
}
