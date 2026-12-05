import type { Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

function todayAt(time: string): string {
  return `${new Date().toISOString().slice(0, 10)}T${time}`;
}

async function addChore(page: Page, title: string, when?: string): Promise<void> {
  await page.getByRole("link", { name: "Chores" }).click();
  await page.getByRole("button", { name: "New chore" }).click();
  await page.getByLabel("Chore", { exact: true }).fill(title);
  if (when) await page.getByLabel("When").fill(when);
  await page.getByRole("button", { name: "Add chore" }).click();
}

test("a chore planned for today shows on the week grid and the home page", async ({ page }) => {
  await setUpHome(page);

  await walkFlow(page, "plan-a-chore", [
    async () => {
      await page.getByRole("link", { name: "Chores" }).click();
      await expect(page.getByRole("grid", { name: "This week" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "New chore" }).click();
      await expect(page.getByRole("form", { name: "New chore" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Chore", { exact: true }).fill("Vacuum the lounge");
      await page.getByLabel("Who").selectOption({ label: "Alex" });
      await page.getByLabel("When").fill(todayAt("23:30"));
    },
    async () => {
      await page.getByRole("button", { name: "Add chore" }).click();
      await expect(page.getByRole("grid", { name: "This week" })).toContainText("Vacuum the lounge");
    },
    async () => {
      await page.getByRole("link", { name: "Today" }).click();
      await expect(page.getByRole("region", { name: "Today’s chores" })).toContainText("Vacuum the lounge");
    },
  ]);
});

test("a chore with no time waits in the not planned list", async ({ page }) => {
  await setUpHome(page);

  await walkFlow(page, "chore-for-later", [
    async () => {
      await page.getByRole("link", { name: "Chores" }).click();
      await page.getByRole("button", { name: "New chore" }).click();
      await page.getByLabel("Chore", { exact: true }).fill("Clean the shower");
    },
    async () => {
      await page.getByRole("button", { name: "Add chore" }).click();
      await expect(page.getByRole("region", { name: "Not planned yet" })).toContainText("Clean the shower");
    },
  ]);
});

test("ticking off a chore can be undone", async ({ page }) => {
  await setUpHome(page);
  await addChore(page, "Water the plants", todayAt("23:00"));

  await walkFlow(page, "tick-off-and-undo", [
    async () => {
      await page.getByRole("link", { name: "Today" }).click();
      await expect(page.getByRole("region", { name: "Today’s chores" })).toContainText("Water the plants");
    },
    async () => {
      await page.getByRole("button", { name: "Tick off Water the plants" }).click();
      await expect(page.getByRole("status")).toContainText("Ticked off: Water the plants");
    },
    async () => {
      await page.getByRole("status").getByRole("button", { name: "Undo" }).click();
      await expect(page.getByRole("button", { name: "Tick off Water the plants" })).toBeVisible();
    },
  ]);
});
