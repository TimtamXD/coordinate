import { memoryStore } from "./support/memoryStore";
import { claimTodaysParty } from "../../src/motion/allDoneParty";

function brokenStore(): Storage {
  const store = memoryStore();
  store.getItem = () => { throw new Error("storage is off"); };
  store.setItem = () => { throw new Error("storage is off"); };
  return store;
}

describe("the all done today party", () => {
  it("plays the first time a household finishes the day", () => {
    // Act
    const isParty = claimTodaysParty(memoryStore(), "home-1", "2026-12-05");

    // Assert
    expect(isParty).toBe(true);
  });

  it("plays only once a day, even after an undo and a second finish", () => {
    // Arrange
    const store = memoryStore();
    claimTodaysParty(store, "home-1", "2026-12-05");

    // Act
    const isParty = claimTodaysParty(store, "home-1", "2026-12-05");

    // Assert
    expect(isParty).toBe(false);
  });

  it("plays again the next day", () => {
    // Arrange
    const store = memoryStore();
    claimTodaysParty(store, "home-1", "2026-12-05");

    // Act
    const isParty = claimTodaysParty(store, "home-1", "2026-12-06");

    // Assert
    expect(isParty).toBe(true);
  });

  it("keeps each household's party separate", () => {
    // Arrange
    const store = memoryStore();
    claimTodaysParty(store, "home-1", "2026-12-05");

    // Act
    const isParty = claimTodaysParty(store, "home-2", "2026-12-05");

    // Assert
    expect(isParty).toBe(true);
  });

  it("still celebrates when the browser blocks saved data", () => {
    // Act
    const isParty = claimTodaysParty(brokenStore(), "home-1", "2026-12-05");

    // Assert
    expect(isParty).toBe(true);
  });
});
