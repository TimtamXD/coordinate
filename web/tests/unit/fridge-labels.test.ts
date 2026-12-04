import { amountLabel, dueLabel } from "../../src/fridge/fridgeLabels";
import { item } from "./builders";

const today = "2026-12-05";

describe("how fridge items read", () => {
  it.each([
    ["2026-12-05", "today"],
    ["2026-12-06", "tomorrow"],
    ["2026-12-14", "in 9 days"],
    ["2026-12-04", "yesterday"],
    ["2026-12-02", "3 days ago"],
  ])("food due %s reads as %s", (useBy, label) => {
    expect(dueLabel(item("Milk", { use_by: useBy }), today)).toBe(label);
  });

  it("food without a date says no date", () => {
    expect(dueLabel(item("Butter"), today)).toBe("no date");
  });

  it("shows one litre of milk as 1 L", () => {
    expect(amountLabel(item("Milk", { quantity: 1, unit: "L" }))).toBe("1 L");
  });

  it("shows a count with no unit as just the number", () => {
    expect(amountLabel(item("Eggs", { quantity: 4 }))).toBe("4");
  });

  it("rounds half a kilo of rice to a tidy 0.5 kg", () => {
    expect(amountLabel(item("Rice", { quantity: 0.5000000001, unit: "kg" }))).toBe("0.5 kg");
  });
});
