import type { ReactNode } from "react";
import type { Member } from "../api/household.types";
import type { SoundPlayer } from "./soundNotes.types";

export interface Celebrations {
  celebrateTick: (from: Element | null) => void;
  throwParty: (people: Member[]) => void;
  cancelParty: () => void;
  shareNews: (text: string) => void;
  sounds: SoundPlayer;
}

export interface CelebrationProviderProps {
  children: ReactNode;
  store?: Storage;
  openAudio?: () => AudioContext | null;
}

export interface ScreenPoint {
  x: number;
  y: number;
}
