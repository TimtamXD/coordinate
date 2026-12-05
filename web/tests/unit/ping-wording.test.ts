import { characterCount, reachedText, reminderTime, instantFromLocalTime } from "../../src/notifications/pingWording";

describe("what a ping says back to the person who sent it", () => {
  it.each([
    ["banner", "Sent. Sam gets a banner now."],
    ["in_app", "Sent. Sam will see it next time they open Coordinate."],
    ["quiet", "Sent. It’s quiet overnight for Sam, so they’ll see it in the morning."],
  ] as const)("when it reached Sam as %s, says “%s”", (reached, text) => {
    expect(reachedText(reached, "Sam")).toBe(text);
  });

  it("counts characters against the 140 a ping can hold", () => {
    expect(characterCount("Take the bins out, the truck’s on our street")).toBe("44 / 140");
  });
});

describe("times for reminders", () => {
  it("turns the time picked on this device into an exact moment for the server", () => {
    expect(instantFromLocalTime("2026-12-05T18:00")).toBe(new Date(2026, 11, 5, 18, 0).toISOString());
  });

  it("shows a reminder today with its clock time", () => {
    const now = new Date(2026, 11, 5, 9, 0);
    const due = new Date(2026, 11, 5, 18, 0).toISOString();

    expect(reminderTime(due, now)).toBe("Today · 6:00pm");
  });

  it("shows a reminder on another day with its day and date", () => {
    const now = new Date(2026, 11, 5, 9, 0);
    const due = new Date(2026, 11, 6, 10, 0).toISOString();

    expect(reminderTime(due, now)).toBe("Sun 6 Dec · 10:00am");
  });
});
