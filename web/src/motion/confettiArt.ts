import type { ScreenPoint } from "./celebration.types";
import type { ConfettiPiece, ConfettiShape } from "./confettiPieces.types";

const INK = "#1d1d1d";
const PIECE_SIZE = 18;
const SQUIGGLE = "M2 12c2-6 4 2 6-4s4 2 6-4";

function shapeArt(shape: ConfettiShape, tone: string): string {
  if (shape === "star") return `<path d="M9 1.5l2.2 4.6 5 .7-3.6 3.5.9 5L9 13l-4.5 2.3.9-5L1.8 6.8l5-.7z" fill="${tone}" stroke="${INK}" stroke-width="1.6" stroke-linejoin="round"/>`;
  if (shape === "dot") return `<circle cx="9" cy="9" r="6" fill="${tone}" stroke="${INK}" stroke-width="1.6"/>`;
  return `<path d="${SQUIGGLE}" fill="none" stroke="${INK}" stroke-width="5" stroke-linecap="round"/><path d="${SQUIGGLE}" fill="none" stroke="${tone}" stroke-width="2.6" stroke-linecap="round"/>`;
}

function flightPath(piece: ConfettiPiece, origin: ScreenPoint | null, layerSize: ScreenPoint): Keyframe[] {
  if (!origin) {
    const startX = piece.startX * layerSize.x;
    return [
      { transform: `translate(${startX}px, -${PIECE_SIZE * 2}px) rotate(0deg)` },
      { transform: `translate(${startX + piece.driftX}px, ${layerSize.y + PIECE_SIZE}px) rotate(${piece.spinDegrees}deg)` },
    ];
  }
  const startX = origin.x - PIECE_SIZE / 2;
  const startY = origin.y - PIECE_SIZE / 2;
  return [
    { transform: `translate(${startX}px, ${startY}px) rotate(0deg) scale(.4)` },
    { transform: `translate(${startX + piece.driftX * 0.6}px, ${startY - piece.rise}px) rotate(${piece.spinDegrees * 0.4}deg) scale(1.1)`, offset: 0.35 },
    { transform: `translate(${startX + piece.driftX}px, ${startY + piece.rise}px) rotate(${piece.spinDegrees}deg) scale(.9)`, opacity: 0 },
  ];
}

export function launchPiece(layer: HTMLElement, piece: ConfettiPiece, origin: ScreenPoint | null): void {
  const art = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  art.setAttribute("viewBox", `0 0 ${PIECE_SIZE} ${PIECE_SIZE}`);
  art.setAttribute("class", "confetti-piece");
  art.innerHTML = shapeArt(piece.shape, piece.tone);
  layer.appendChild(art);
  if (typeof art.animate !== "function") {
    art.remove();
    return;
  }
  const layerSize = { x: layer.clientWidth || window.innerWidth, y: layer.clientHeight || window.innerHeight };
  const flight = art.animate(flightPath(piece, origin, layerSize), { duration: piece.durationMs, delay: piece.delayMs, easing: "cubic-bezier(.25,.6,.4,1)", fill: "both" });
  flight.onfinish = () => art.remove();
  flight.oncancel = () => art.remove();
}

export function centreOf(element: Element | null): ScreenPoint | null {
  if (!element) return null;
  const box = element.getBoundingClientRect();
  return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
}
