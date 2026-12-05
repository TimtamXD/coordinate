import { CONFETTI_SHAPES, CONFETTI_TONES, confettiPieces } from "../../src/motion/confettiPieces";

const alwaysHalf = () => 0.5;
const steppingRandom = () => {
  let step = 0;
  return () => (step++ % 7) / 7;
};

describe("cartoon confetti", () => {
  it("throws a small handful from a ticked chore", () => {
    // Act
    const pieces = confettiPieces("burst", alwaysHalf);

    // Assert
    expect(pieces).toHaveLength(12);
  });

  it("throws a full shower for the all done party on a phone", () => {
    // Act
    const pieces = confettiPieces("party", alwaysHalf, { isPhone: true });

    // Assert
    expect(pieces).toHaveLength(40);
  });

  it("throws a bigger shower on a wide screen", () => {
    // Act
    const pieces = confettiPieces("party", alwaysHalf, { isPhone: false });

    // Assert
    expect(pieces).toHaveLength(60);
  });

  it("only uses the household colours and the cartoon shapes", () => {
    // Act
    const pieces = confettiPieces("party", steppingRandom());

    // Assert
    pieces.forEach((piece) => {
      expect(CONFETTI_TONES).toContain(piece.tone);
      expect(CONFETTI_SHAPES).toContain(piece.shape);
    });
  });

  it("mixes every colour and every shape into a shower", () => {
    // Act
    const pieces = confettiPieces("party", steppingRandom());

    // Assert
    expect(new Set(pieces.map((piece) => piece.tone)).size).toBe(CONFETTI_TONES.length);
    expect(new Set(pieces.map((piece) => piece.shape)).size).toBe(CONFETTI_SHAPES.length);
  });

  it("keeps a burst short so it never holds anyone up", () => {
    // Act
    const longest = Math.max(...confettiPieces("burst", () => 0.99).map((piece) => piece.delayMs + piece.durationMs));

    // Assert
    expect(longest).toBeLessThanOrEqual(800);
  });

  it("lets the party shower land within three seconds", () => {
    // Act
    const longest = Math.max(...confettiPieces("party", () => 0.99).map((piece) => piece.delayMs + piece.durationMs));

    // Assert
    expect(longest).toBeLessThanOrEqual(3000);
  });

  it("sends a burst both left and right", () => {
    // Act
    const drifts = confettiPieces("burst", steppingRandom()).map((piece) => piece.driftX);

    // Assert
    expect(Math.min(...drifts)).toBeLessThan(0);
    expect(Math.max(...drifts)).toBeGreaterThan(0);
  });
});
