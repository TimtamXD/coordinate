import { expect, openAccountMenu, setUpHome, test } from "./household-fixture";
import { addChore, todayAt } from "./chore-steps";
import { walkFlow } from "./flows/walkFlow";

test("ticking off today's chore starts the household streak", async ({ page }) => {
  await setUpHome(page);
  await addChore(page, "Water the plants", todayAt("23:00"));
  const streak = page.getByRole("region", { name: "Household streak" });

  await walkFlow(page, "keep-a-streak", [
    async () => {
      await page.getByRole("link", { name: "Today" }).click();
      await expect(streak).toContainText("Start a new streak today");
      await page.getByRole("button", { name: "Tick off Water the plants" }).click();
    },
    async () => {
      await expect(streak).toContainText("1 day in a row");
      await expect(streak).toContainText("Best: 1 day");
    },
  ]);
});

test("the household can change its treat and see the team goal fill up", async ({ page }) => {
  await setUpHome(page);
  const goal = page.getByRole("region", { name: "Team goal this week" });

  await walkFlow(page, "set-a-team-goal", [
    async () => {
      await addChore(page, "Water the plants", todayAt("23:00"));
      await expect(goal).toContainText("0 of");
    },
    async () => {
      await goal.getByRole("button", { name: "Change treat" }).click();
      await page.getByLabel("Treat").fill("Pizza night");
      await page.getByLabel("Goal in minutes a week").fill("15");
      await page.getByRole("button", { name: "Save goal" }).click();
      await expect(goal).toContainText("Pizza night");
    },
    async () => {
      await page.getByRole("link", { name: "Today" }).click();
      await page.getByRole("button", { name: "Tick off Water the plants" }).click();
      await page.getByRole("link", { name: "Chores" }).click();
      await expect(goal).toContainText("You did it. Enjoy Pizza night.");
    },
  ]);
});

test("a goal far too big is not saved", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Chores" }).click();
  const goal = page.getByRole("region", { name: "Team goal this week" });

  await goal.getByRole("button", { name: "Change treat" }).click();
  await page.getByLabel("Goal in minutes a week").fill("5000");
  await page.getByRole("button", { name: "Save goal" }).click();

  await expect(page.getByRole("form", { name: "Team goal" })).toBeVisible();
});

test("the first chore earns a sticker for the household's sticker book", async ({ page }) => {
  await setUpHome(page);
  await addChore(page, "Water the plants", todayAt("23:00"));

  await walkFlow(page, "collect-stickers", [
    async () => {
      await page.getByRole("link", { name: "Today" }).click();
      await page.getByRole("button", { name: "Tick off Water the plants" }).click();
    },
    async () => {
      await expect(page.locator(".news-sticker")).toHaveText("New sticker: First chore");
    },
    async () => {
      await page.getByRole("link", { name: "People" }).first().click();
      await expect(page.getByRole("listitem", { name: "First chore: earned" })).toBeVisible();
      await expect(page.getByRole("listitem", { name: /10 chores: / })).toBeVisible();
    },
  ]);
});

test("a person can hide the games, and only for themselves", async ({ page }) => {
  await setUpHome(page);
  const streak = page.getByRole("region", { name: "Household streak" });

  await walkFlow(page, "hide-the-games", [
    async () => {
      await expect(streak).toBeVisible();
      await openAccountMenu(page);
    },
    async () => {
      await page.getByRole("switch", { name: "Games" }).click();
      await expect(page.getByRole("switch", { name: "Games" })).toHaveAttribute("aria-checked", "false");
    },
    async () => {
      await page.keyboard.press("Escape");
      await page.reload();
      await expect(page.getByRole("region", { name: "Today’s chores" })).toBeVisible();
      await expect(streak).toHaveCount(0);
    },
  ]);
});
