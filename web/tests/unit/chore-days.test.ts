import { choreDays } from "../../src/chores/choreDays";
import { buildWeekGrid } from "../../src/chores/weekGrid";
import { chore, member } from "./builders";

const monday = "2026-11-30";
const alex = member("Alex");
const sam = member("Sam");

describe("the chores for each day on a phone", () => {
  it("gives every day of the week a card, even an empty one", () => {
    const grid = buildWeekGrid([], [alex], monday);

    const days = choreDays(grid);

    expect(days.map((day) => day.date)).toEqual(["2026-11-30", "2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-05", "2026-12-06"]);
  });

  it("puts Alex's and Sam's Saturday chores together in time order", () => {
    const dishes = chore("Dishes", { assignee_id: "alex", starts_at: "2026-12-05T19:00:00" });
    const groceries = chore("Groceries", { assignee_id: "sam", starts_at: "2026-12-05T17:00:00" });
    const grid = buildWeekGrid([dishes, groceries], [alex, sam], monday);

    const saturday = choreDays(grid)[5];

    expect(saturday.chores.map((planned) => `${planned.chore.title} for ${planned.personName}`)).toEqual(["Groceries for Sam", "Dishes for Alex"]);
  });

  it("names a chore nobody has taken as for Anyone", () => {
    const bins = chore("Bins", { starts_at: "2026-12-06T19:00:00" });
    const grid = buildWeekGrid([bins], [alex], monday);

    const sunday = choreDays(grid)[6];

    expect(sunday.chores[0].personName).toBe("Anyone");
  });
});
