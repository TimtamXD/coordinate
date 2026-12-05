export type ConfettiKind = "burst" | "party";
export type ConfettiShape = "star" | "dot" | "squiggle";

export interface ConfettiPiece {
  shape: ConfettiShape;
  tone: string;
  startX: number;
  driftX: number;
  rise: number;
  spinDegrees: number;
  delayMs: number;
  durationMs: number;
}

export interface ConfettiScreen {
  isPhone: boolean;
}
