export type SoundName = "pop" | "bloop" | "chime" | "party";

export interface SoundNote {
  hertz: number;
  slideToHertz?: number;
  startSeconds: number;
  lengthSeconds: number;
  wave: OscillatorType;
  volume: number;
}

export interface SoundPlayer {
  play: (name: SoundName) => void;
  isMuted: () => boolean;
  setMuted: (isMuted: boolean) => void;
}
