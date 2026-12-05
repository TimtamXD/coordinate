import type { Page } from "@playwright/test";
import { expect, openAccountMenu, setUpHome, test } from "./household-fixture";

const PHONE = { width: 390, height: 844 };

async function setUpHomeOnPhone(page: Page): Promise<void> {
  await setUpHome(page);
  await page.setViewportSize(PHONE);
}

async function hasNoSidewaysScroll(page: Page): Promise<boolean> {
  return page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
}

function todayAt(time: string): string {
  return `${new Date().toISOString().slice(0, 10)}T${time}`;
}

test("on a phone the four places sit in a tab bar instead of the sidebar", async ({ page }) => {
  await setUpHomeOnPhone(page);

  const tabs = page.getByRole("navigation", { name: "Places" });

  await expect(tabs.getByRole("link")).toHaveText(["Today", "Chores", "Fridge", "People"]);
  await expect(page.getByRole("navigation", { name: "Main" })).toBeHidden();
});

test("tapping a tab opens that place and marks the tab as current", async ({ page }) => {
  await setUpHomeOnPhone(page);

  await page.getByRole("navigation", { name: "Places" }).getByRole("link", { name: "Fridge" }).click();

  await expect(page.getByRole("heading", { level: 1, name: "Fridge & house" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Fridge" })).toHaveAttribute("aria-current", "page");
});

for (const place of ["Today", "Chores", "Fridge", "People"]) {
  test(`${place} does not scroll sideways on a phone`, async ({ page }) => {
    await setUpHomeOnPhone(page);

    await page.getByRole("navigation", { name: "Places" }).getByRole("link", { name: place }).click();

    expect(await hasNoSidewaysScroll(page)).toBe(true);
  });
}

test("the account button holds feedback, your account, switching household and sign out", async ({ page }) => {
  await setUpHomeOnPhone(page);

  await openAccountMenu(page);
  const sheet = page.getByRole("dialog", { name: "Alex" });

  await expect(sheet.getByRole("button", { name: /Our place/ })).toBeVisible();
  await expect(sheet.getByRole("link", { name: /Send feedback/ })).toBeVisible();
  await expect(sheet.getByRole("link", { name: /Your account/ })).toBeVisible();
  await expect(sheet.getByRole("button", { name: "Sign out" })).toBeVisible();
});

test("the account sheet closes with its Close button", async ({ page }) => {
  await setUpHomeOnPhone(page);
  await openAccountMenu(page);

  await page.getByRole("button", { name: "Close" }).click();

  await expect(page.getByRole("dialog", { name: "Alex" })).toBeHidden();
});

test("feedback opened from the account sheet goes back where you were", async ({ page }) => {
  await setUpHomeOnPhone(page);
  await page.getByRole("link", { name: "Chores" }).click();
  await openAccountMenu(page);

  await page.getByRole("link", { name: /Send feedback/ }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Send feedback" })).toBeVisible();
  await page.getByRole("button", { name: "Back", exact: true }).click();

  await expect(page.getByRole("heading", { level: 1, name: "Chores" })).toBeVisible();
});

test("signing out works from the account sheet", async ({ page }) => {
  await setUpHomeOnPhone(page);
  await openAccountMenu(page);

  await page.getByRole("button", { name: "Sign out" }).click();

  await expect(page.getByRole("link", { name: "Make an account" })).toBeVisible();
});

test("on a phone chores show as a week strip and one card per day", async ({ page }) => {
  await setUpHomeOnPhone(page);
  await page.getByRole("link", { name: "Chores" }).click();

  await page.getByRole("button", { name: "New chore" }).click();
  await page.getByLabel("Chore", { exact: true }).fill("Vacuum the lounge");
  await page.getByLabel("When").fill(todayAt("23:30"));
  await page.getByRole("button", { name: "Add chore" }).click();

  await expect(page.getByRole("navigation", { name: "Days this week" })).toBeVisible();
  await expect(page.getByRole("region", { name: /today/ })).toContainText("Vacuum the lounge");
  await expect(page.getByRole("grid", { name: "This week" })).toBeHidden();
});

test("on a phone the new chore form opens as a sheet with its button in reach", async ({ page }) => {
  await setUpHomeOnPhone(page);
  await page.getByRole("link", { name: "Chores" }).click();

  await page.getByRole("button", { name: "New chore" }).click();
  const addChore = page.getByRole("button", { name: "Add chore" });

  await expect(addChore).toBeInViewport();
  await expect(page.getByRole("form", { name: "New chore" })).toHaveCSS("position", "fixed");
});

test("on a phone fridge items are rows with big plus and minus buttons", async ({ page }) => {
  await setUpHomeOnPhone(page);
  await page.getByRole("link", { name: "Fridge", exact: true }).click();
  await page.getByRole("button", { name: "Add item" }).click();
  await page.getByLabel("Item", { exact: true }).fill("Eggs");
  await page.getByLabel("How much").fill("12");
  await page.getByRole("button", { name: "Add to fridge" }).click();

  await page.getByRole("button", { name: "One less Eggs" }).click();

  await expect(page.getByRole("list", { name: "Fridge" })).toContainText("11");
  await expect(page.getByRole("table")).toBeHidden();
  const minus = await page.getByRole("button", { name: "One less Eggs" }).boundingBox();
  expect(minus?.height).toBeGreaterThanOrEqual(44);
});

test("the undo note sits above the tab bar", async ({ page }) => {
  await setUpHomeOnPhone(page);
  await page.getByRole("link", { name: "Fridge", exact: true }).click();
  await page.getByRole("button", { name: "Add item" }).click();
  await page.getByLabel("Item", { exact: true }).fill("Eggs");
  await page.getByLabel("How much").fill("12");
  await page.getByRole("button", { name: "Add to fridge" }).click();

  await page.getByRole("button", { name: "One less Eggs" }).click();
  const undoNote = await page.getByRole("status").filter({ hasText: "Undo" }).boundingBox();
  const tabBar = await page.getByRole("navigation", { name: "Places" }).boundingBox();

  expect((undoNote?.y ?? 0) + (undoNote?.height ?? 0)).toBeLessThanOrEqual(tabBar?.y ?? 0);
});

test("Back on feedback opened straight from a link goes to Today, not out of the app", async ({ page }) => {
  await setUpHomeOnPhone(page);
  await page.goto("about:blank");
  await page.goto("/feedback");

  await page.getByRole("button", { name: "Back", exact: true }).click();

  await expect(page.getByRole("link", { name: "Today" })).toHaveAttribute("aria-current", "page");
});
