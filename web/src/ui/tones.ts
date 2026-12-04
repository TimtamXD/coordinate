import type { Tone } from "./ui.types";

const KNOWN_TONES: Tone[] = ["sky", "salmon", "pink", "butter", "mint", "lilac", "stone"];

export function toneClass(tone: string): string {
  return KNOWN_TONES.includes(tone as Tone) ? `tone-${tone}` : "tone-stone";
}
