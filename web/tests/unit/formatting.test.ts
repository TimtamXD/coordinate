import { clockTime, dayLabel, longDate, mondayOf, shiftWeek, weekDays } from "../../src/time/formatting";

describe("how times and days read on screen", () => {
  it("shows nine in the morning as 9:00am", () => {
    expect(clockTime("2026-12-05T09:00:00")).toBe("9:00am");
  });

  it("shows half past twelve as 12:30pm", () => {
    expect(clockTime("2026-12-05T12:30:00")).toBe("12:30pm");
  });

  it("shows midnight as 12:00am", () => {
    expect(clockTime("2026-12-05T00:00:00")).toBe("12:00am");
  });

  it("names a day by its short weekday and date", () => {
    expect(dayLabel("2026-12-05")).toBe("Sat 5");
  });

  it("writes today's date in full for the greeting", () => {
    expect(longDate("2026-12-05")).toBe("Saturday, 5 December");
  });

  it("starts the week on the Monday before a Saturday", () => {
    expect(mondayOf("2026-12-05")).toBe("2026-11-30");
  });

  it("treats a Sunday as the end of its week, not the start of the next", () => {
    expect(mondayOf("2026-12-06")).toBe("2026-11-30");
  });

  it("lists the seven days of a week across a month end", () => {
    expect(weekDays("2026-11-30")).toEqual(["2026-11-30", "2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-05", "2026-12-06"]);
  });

  it("moves to next week and back again", () => {
    expect(shiftWeek(shiftWeek("2026-11-30", 1), -1)).toBe("2026-11-30");
  });

  it("moves across the new year", () => {
    expect(shiftWeek("2026-12-28", 1)).toBe("2027-01-04");
  });
});
