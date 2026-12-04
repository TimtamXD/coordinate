import { expect, setUpHome, test } from "./household-fixture";

test("a chore planned for today shows on the week grid and the home page", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Chores" }).click();

  await page.getByRole("button", { name: "New chore" }).click();
  await page.getByLabel("Chore", { exact: true }).fill("Vacuum the lounge");
  await page.getByLabel("Who").selectOption({ label: "Alex" });
  await page.getByLabel("When").fill(`${new Date().toISOString().slice(0, 10)}T23:30`);
  await page.getByRole("button", { name: "Add chore" }).click();

  await expect(page.getByRole("grid", { name: "This week" })).toContainText("Vacuum the lounge");
  await page.getByRole("link", { name: "Home" }).click();
  await expect(page.getByRole("region", { name: "Today’s chores" })).toContainText("Vacuum the lounge");
});

test("ticking off a chore can be undone", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Chores" }).click();
  await page.getByRole("button", { name: "New chore" }).click();
  await page.getByLabel("Chore", { exact: true }).fill("Water the plants");
  await page.getByLabel("When").fill(`${new Date().toISOString().slice(0, 10)}T23:00`);
  await page.getByRole("button", { name: "Add chore" }).click();
  await page.getByRole("link", { name: "Home" }).click();

  await page.getByRole("button", { name: "Tick off Water the plants" }).click();
  await expect(page.getByRole("status")).toContainText("Ticked off: Water the plants");
  await page.getByRole("status").getByRole("button", { name: "Undo" }).click();

  await expect(page.getByRole("button", { name: "Tick off Water the plants" })).toBeVisible();
});

test("a chore with no time waits in the not planned list", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Chores" }).click();

  await page.getByRole("button", { name: "New chore" }).click();
  await page.getByLabel("Chore", { exact: true }).fill("Clean the shower");
  await page.getByRole("button", { name: "Add chore" }).click();

  await expect(page.getByRole("region", { name: "Not planned yet" })).toContainText("Clean the shower");
});
