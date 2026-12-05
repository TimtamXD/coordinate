import type { ConfettiKind, ConfettiPiece, ConfettiScreen, ConfettiShape } from "./confettiPieces.types";

export const CONFETTI_TONES = ["#f9b5a2", "#f6e08d", "#f7cee0", "#b6d5f4", "#bfe3c9", "#dcd3f5"];
export const CONFETTI_SHAPES: ConfettiShape[] = ["star", "dot", "squiggle"];

const BURST_PIECES = 12;
const PARTY_PIECES_ON_PHONE = 40;
const PARTY_PIECES_WIDE = 60;
const BURST_SPREAD_PIXELS = 180;
const PARTY_DRIFT_PIXELS = 80;

function pieceCount(kind: ConfettiKind, screen: ConfettiScreen): number {
  if (kind === "burst") return BURST_PIECES;
  return screen.isPhone ? PARTY_PIECES_ON_PHONE : PARTY_PIECES_WIDE;
}

function burstPiece(random: () => number): Omit<ConfettiPiece, "shape" | "tone"> {
  return {
    startX: 0,
    driftX: (random() - 0.5) * BURST_SPREAD_PIXELS,
    rise: 50 + random() * 70,
    spinDegrees: (random() - 0.5) * 540,
    delayMs: random() * 60,
    durationMs: 560 + random() * 180,
  };
}

function partyPiece(random: () => number): Omit<ConfettiPiece, "shape" | "tone"> {
  return {
    startX: random(),
    driftX: (random() - 0.5) * PARTY_DRIFT_PIXELS,
    rise: 0,
    spinDegrees: (random() - 0.5) * 720,
    delayMs: random() * 600,
    durationMs: 1600 + random() * 800,
  };
}

export function confettiPieces(kind: ConfettiKind, random: () => number = Math.random, screen: ConfettiScreen = { isPhone: true }): ConfettiPiece[] {
  return Array.from({ length: pieceCount(kind, screen) }, (_, index) => ({
    shape: CONFETTI_SHAPES[index % CONFETTI_SHAPES.length],
    tone: CONFETTI_TONES[index % CONFETTI_TONES.length],
    ...(kind === "burst" ? burstPiece(random) : partyPiece(random)),
  }));
}
