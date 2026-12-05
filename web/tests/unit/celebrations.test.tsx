import { act, render, screen } from "@testing-library/react";
import { CelebrationProvider, useCelebrations } from "../../src/motion/CelebrationProvider";
import type { Celebrations } from "../../src/motion/celebration.types";
import { memoryStore } from "./support/memoryStore";

function setReducedMotion(isReduced: boolean) {
  window.matchMedia = ((query: string) => ({ matches: isReduced && query.includes("reduce"), media: query, addEventListener: vi.fn(), removeEventListener: vi.fn() })) as unknown as typeof window.matchMedia;
}

function renderCelebrations(): { celebrations: () => Celebrations } {
  let captured: Celebrations | null = null;
  function Capture() {
    captured = useCelebrations();
    return null;
  }
  render(<CelebrationProvider store={memoryStore()} openAudio={() => null}><Capture /></CelebrationProvider>);
  return { celebrations: () => captured as unknown as Celebrations };
}

describe("celebrations", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("tells screen reader users when the whole day is done", () => {
    // Arrange
    setReducedMotion(false);
    const { celebrations } = renderCelebrations();

    // Act
    act(() => celebrations().throwParty([]));

    // Assert
    expect(document.querySelector("[aria-live=polite]")).toHaveTextContent("All done today");
  });

  it("shows a big All done today banner during the party", () => {
    // Arrange
    setReducedMotion(false);
    const { celebrations } = renderCelebrations();

    // Act
    act(() => celebrations().throwParty([]));

    // Assert
    expect(screen.getByText("All done today!")).toBeInTheDocument();
  });

  it("clears the party away after a few seconds", () => {
    // Arrange
    setReducedMotion(false);
    const { celebrations } = renderCelebrations();
    act(() => celebrations().throwParty([]));

    // Act
    act(() => vi.advanceTimersByTime(3500));

    // Assert
    expect(screen.queryByText("All done today!")).not.toBeInTheDocument();
  });

  it("stops the party straight away when the chore is undone", () => {
    // Arrange
    setReducedMotion(false);
    const { celebrations } = renderCelebrations();
    act(() => celebrations().throwParty([]));

    // Act
    act(() => celebrations().cancelParty());

    // Assert
    expect(screen.queryByText("All done today!")).not.toBeInTheDocument();
  });

  it("shows a still Nice! sticker instead of flying confetti when motion is reduced", () => {
    // Arrange
    setReducedMotion(true);
    const { celebrations } = renderCelebrations();

    // Act
    act(() => celebrations().celebrateTick(null));

    // Assert
    expect(screen.getByText("Nice!")).toBeInTheDocument();
  });

  it("throws no flying confetti when motion is reduced", () => {
    // Arrange
    setReducedMotion(true);
    const { celebrations } = renderCelebrations();

    // Act
    act(() => celebrations().throwParty([]));

    // Assert
    expect(document.querySelectorAll(".confetti-piece")).toHaveLength(0);
  });

  it("keeps the confetti hidden from screen readers", () => {
    // Arrange
    setReducedMotion(false);
    const { celebrations } = renderCelebrations();

    // Act
    act(() => celebrations().celebrateTick(null));

    // Assert
    expect(document.querySelector(".confetti-layer")).toHaveAttribute("aria-hidden", "true");
  });

  it("shares sticker news without covering the undo note, and reads it out", () => {
    // Arrange
    setReducedMotion(false);
    const { celebrations } = renderCelebrations();

    // Act
    act(() => celebrations().shareNews("New sticker: First chore"));

    // Assert
    expect(screen.getByText("New sticker: First chore", { selector: ".news-sticker" })).toBeInTheDocument();
    expect(document.querySelector("[aria-live=polite]")).toHaveTextContent("New sticker: First chore");
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });
});
