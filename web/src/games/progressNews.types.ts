export interface SeenProgress {
  stickers: string[];
  treatWeeks: string[];
}

export interface ProgressNews {
  messages: string[];
  isTreatNew: boolean;
  nextSeen: SeenProgress;
}
