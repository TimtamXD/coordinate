import { buildWeekGrid } from "../../src/chores/weekGrid";
import { chore, member } from "./builders";

const monday = "2026-11-30";
const alex = member("Alex");
const sam = member("Sam");

describe("the chores week grid", () => {
  it("gives each person a row", () => {
    const grid = buildWeekGrid([], [alex, sam], monday);

    expect(grid.rows.map((row) => row.name)).toEqual(["Alex", "Sam"]);
  });

  it("puts Saturday's vacuuming in Alex's Saturday box", () => {
    const vacuum = chore("Vacuum", { assignee_id: "alex", starts_at: "2026-12-05T09:00:00" });

    const grid = buildWeekGrid([vacuum], [alex, sam], monday);

    expect(grid.rows[0].days[5].chores).toEqual([vacuum]);
  });

  it("orders two chores on the same day by time", () => {
    const plants = chore("Plants", { assignee_id: "alex", starts_at: "2026-12-05T18:00:00" });
    const vacuum = chore("Vacuum", { assignee_id: "alex", starts_at: "2026-12-05T09:00:00" });

    const grid = buildWeekGrid([plants, vacuum], [alex], monday);

    expect(grid.rows[0].days[5].chores.map((planned) => planned.title)).toEqual(["Vacuum", "Plants"]);
  });

  it("adds an Anyone row only when a planned chore has nobody yet", () => {
    const bins = chore("Bins", { starts_at: "2026-12-06T19:00:00" });

    const grid = buildWeekGrid([bins], [alex], monday);

    expect(grid.rows.map((row) => row.name)).toEqual(["Alex", "Anyone"]);
  });

  it("keeps chores without a time in the not planned list", () => {
    const shower = chore("Clean the shower", { cadence: "fortnightly" });

    const grid = buildWeekGrid([shower], [alex], monday);

    expect(grid.notPlanned).toEqual([shower]);
  });

  it("counts each person's chores and minutes for the week", () => {
    const vacuum = chore("Vacuum", { assignee_id: "alex", minutes: 30, starts_at: "2026-12-05T09:00:00" });
    const plants = chore("Plants", { assignee_id: "alex", minutes: 20, starts_at: "2026-12-05T18:00:00" });

    const grid = buildWeekGrid([vacuum, plants], [alex], monday);

    expect(grid.rows[0].total).toEqual({ chores: 2, minutes: 50 });
  });

  it("says the week is empty when nothing at all is planned or waiting", () => {
    const grid = buildWeekGrid([], [alex], monday);

    expect(grid.isEmpty).toBe(true);
  });
});
