import { charactersLeftNote, feedbackKindLabel, sentAtLabel } from "../../src/feedback/feedbackWording";

describe("how feedback reads on screen", () => {
  it("names each kind of feedback in plain words", () => {
    expect(["idea", "broken", "praise"].map((kind) => feedbackKindLabel(kind as never))).toEqual([
      "Idea",
      "Something’s broken",
      "Praise",
    ]);
  });

  it("says nothing about the limit while there is plenty of room", () => {
    expect(charactersLeftNote(1899)).toBeNull();
  });

  it("counts down once you are within 100 characters of the limit", () => {
    expect(charactersLeftNote(1960)).toBe("40 characters left");
  });

  it("says when the box is full", () => {
    expect(charactersLeftNote(2000)).toBe("No characters left");
  });

  it("says one character, not one characters", () => {
    expect(charactersLeftNote(1999)).toBe("1 character left");
  });

  it("shows when feedback was sent as a weekday, date and time", () => {
    expect(sentAtLabel("2026-12-05T11:40:00")).toBe("Sat 5 Dec, 11:40am");
  });
});
