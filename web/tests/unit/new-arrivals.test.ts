import { renderHook } from "@testing-library/react";
import { useNewArrivals } from "../../src/motion/useNewArrivals";

describe("spotting changes that arrive while the page is open", () => {
  it("treats everything already there on opening as old news", () => {
    // Act
    const { result } = renderHook(() => useNewArrivals(["first", "second"]));

    // Assert
    expect(result.current("first")).toBe(false);
    expect(result.current("second")).toBe(false);
  });

  it("marks a change that shows up later as new", () => {
    // Arrange
    const { result, rerender } = renderHook(({ ids }) => useNewArrivals(ids), { initialProps: { ids: ["first"] } });

    // Act
    rerender({ ids: ["agent-change", "first"] });

    // Assert
    expect(result.current("agent-change")).toBe(true);
    expect(result.current("first")).toBe(false);
  });

  it("waits for the first list to load before deciding what is old", () => {
    // Arrange
    const { result, rerender } = renderHook(({ ids }) => useNewArrivals(ids), { initialProps: { ids: [] as string[] } });

    // Act
    rerender({ ids: ["first"] });

    // Assert
    expect(result.current("first")).toBe(false);
  });
});
