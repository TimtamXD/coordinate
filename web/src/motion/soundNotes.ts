import type { SoundName, SoundNote } from "./soundNotes.types";

export const SOUND_NAMES: SoundName[] = ["pop", "bloop", "chime", "party"];

const PARTY_TUNE_HERTZ = [523, 659, 784, 1047];
const PARTY_NOTE_GAP_SECONDS = 0.09;

const SOUNDS: Record<SoundName, SoundNote[]> = {
  pop: [{ hertz: 520, slideToHertz: 1200, startSeconds: 0, lengthSeconds: 0.12, wave: "sine", volume: 0.2 }],
  bloop: [{ hertz: 300, slideToHertz: 180, startSeconds: 0, lengthSeconds: 0.15, wave: "triangle", volume: 0.15 }],
  chime: [
    { hertz: 880, startSeconds: 0, lengthSeconds: 0.35, wave: "sine", volume: 0.15 },
    { hertz: 1320, startSeconds: 0.08, lengthSeconds: 0.4, wave: "sine", volume: 0.1 },
  ],
  party: PARTY_TUNE_HERTZ.map((hertz, index) => ({ hertz, startSeconds: index * PARTY_NOTE_GAP_SECONDS, lengthSeconds: 0.3, wave: "triangle", volume: 0.15 })),
};

export function soundNotes(name: SoundName): SoundNote[] {
  return SOUNDS[name];
}
