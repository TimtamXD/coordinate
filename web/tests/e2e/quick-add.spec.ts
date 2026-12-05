import type { Page } from "@playwright/test";
import { expect, joinWithCode, personInNewBrowser, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const PHONE = { width: 390, height: 844 };

const addSheet = (page: Page) => page.getByRole("dialog", { name: "Add something" });

async function openAdd(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Add", exact: true }).click();
}

async function pickKind(page: Page, kind: string): Promise<void> {
  await addSheet(page).getByRole("group", { name: "What kind" }).getByRole("button", { name: kind, exact: true }).click();
}

async function addToShoppingList(page: Page, name: string): Promise<void> {
  await openAdd(page);
  await pickKind(page, "Shopping");
  await addSheet(page).getByLabel("What to buy").fill(name);
  await addSheet(page).getByLabel("What to buy").press("Enter");
  await expect(addSheet(page).getByRole("status")).toContainText(`${name} is on the shopping list.`);
  await addSheet(page).getByRole("button", { name: "Close" }).click();
}

async function openShoppingList(page: Page): Promise<void> {
  await page.getByRole("link", { name: "Fridge & house" }).click();
  await page.getByRole("tab", { name: /Shopping list/ }).click();
}

test("on a phone, Add on any page adds shopping, a chore, food and a ping by hand", async ({ page, browser, household }) => {
  const joinCode = await setUpHome(page);
  const samsPage = await personInNewBrowser(browser, household.address, "Sam");
  await joinWithCode(samsPage, joinCode, "Our place");
  await page.reload();
  await page.setViewportSize(PHONE);

  await walkFlow(page, "quick-add", [
    async () => {
      await expect(page.getByRole("navigation", { name: "Places" }).getByRole("button", { name: "Add", exact: true })).toBeVisible();
    },
    async () => {
      await openAdd(page);
      await expect(addSheet(page).getByRole("button", { name: "Shopping" })).toHaveAttribute("aria-pressed", "true");
      await addSheet(page).getByLabel("What to buy").fill("Dishwasher tablets");
    },
    async () => {
      await addSheet(page).getByLabel("What to buy").press("Enter");
      await expect(addSheet(page).getByRole("status")).toContainText("Dishwasher tablets is on the shopping list.");
      await expect(addSheet(page).getByLabel("What to buy")).toHaveValue("");
    },
    async () => {
      await pickKind(page, "Chore");
      await addSheet(page).getByLabel("Chore", { exact: true }).fill("Clean the shower");
      await addSheet(page).getByRole("group", { name: "Who" }).getByRole("button", { name: "Sam" }).click();
      await addSheet(page).getByRole("button", { name: "Add", exact: true }).click();
      await expect(addSheet(page).getByRole("status")).toContainText("Clean the shower is in Not planned yet on Chores.");
    },
    async () => {
      await pickKind(page, "Fridge item");
      await addSheet(page).getByLabel("What", { exact: true }).fill("Greek yoghurt");
      await addSheet(page).getByRole("group", { name: "Where" }).getByRole("button", { name: "Freezer" }).click();
      await addSheet(page).getByRole("button", { name: "Add", exact: true }).click();
      await expect(addSheet(page).getByRole("status")).toContainText("Greek yoghurt is in Fridge & house.");
    },
    async () => {
      await pickKind(page, "Ping");
      await addSheet(page).getByRole("group", { name: "Who to ping" }).getByRole("button", { name: "Sam" }).click();
      await expect(page.getByRole("dialog", { name: "Ping Sam" })).toBeVisible();
      await page.getByRole("dialog", { name: "Ping Sam" }).getByRole("button", { name: "Cancel" }).click();
    },
    async () => {
      await openAdd(page);
      await pickKind(page, "Shopping");
      await addSheet(page).getByRole("button", { name: "Add", exact: true }).click();
      await expect(addSheet(page).getByRole("alert")).toContainText("Type what to buy first.");
    },
    async () => {
      await page.route("**/api/shopping", (route) => route.abort());
      await addSheet(page).getByLabel("What to buy").fill("Oat milk");
      await addSheet(page).getByRole("button", { name: "Add", exact: true }).click();
      await expect(addSheet(page).getByRole("alert")).toContainText("That didn’t save, your words are still here.");
      await expect(addSheet(page).getByLabel("What to buy")).toHaveValue("Oat milk");
      await page.unroute("**/api/shopping");
    },
  ]);

  await addSheet(page).getByRole("button", { name: "Close" }).click();
  await page.getByRole("link", { name: "Chores" }).click();
  await expect(page.getByRole("region", { name: "Not planned yet" })).toContainText("Clean the shower");
});

test("undo straight after adding takes it off the shopping list again", async ({ page }) => {
  await setUpHome(page);
  await openAdd(page);
  await addSheet(page).getByLabel("What to buy").fill("Bin bags");
  await addSheet(page).getByLabel("What to buy").press("Enter");

  await addSheet(page).getByRole("button", { name: "Undo" }).click();
  await addSheet(page).getByRole("button", { name: "Close" }).click();

  await openShoppingList(page);
  await expect(page.getByText("Nothing to buy.")).toBeVisible();
});

test("on a wide screen Add sits in the sidebar, Escape closes it and the words wait for next time", async ({ page }) => {
  await setUpHome(page);

  await page.getByRole("navigation", { name: "Main" }).getByRole("button", { name: "Add", exact: true }).click();
  await addSheet(page).getByLabel("What to buy").fill("Eggs");
  await page.keyboard.press("Escape");
  await expect(addSheet(page)).toHaveCount(0);
  await openAdd(page);

  await expect(addSheet(page).getByLabel("What to buy")).toHaveValue("Eggs");
});

test("the shopping list shows what to buy, and Bought ticks it off with an undo", async ({ page }) => {
  await setUpHome(page);
  await addToShoppingList(page, "Dishwasher tablets");

  await walkFlow(page, "shopping-list", [
    async () => {
      await openShoppingList(page);
      await expect(page.getByRole("tab", { name: "Shopping list · 1" })).toBeVisible();
      await expect(page.getByRole("list", { name: "Shopping list" })).toContainText("Added by Alex");
    },
    async () => {
      await page.getByRole("button", { name: "Bought Dishwasher tablets" }).click();
      await expect(page.getByRole("status")).toContainText("Bought Dishwasher tablets");
    },
    async () => {
      await expect(page.getByText("Nothing to buy. Tap Add to put something on the list.")).toBeVisible();
    },
  ]);

  await page.getByRole("status").getByRole("button", { name: "Undo" }).click();
  await expect(page.getByRole("list", { name: "Shopping list" })).toContainText("Dishwasher tablets");
});

test("on a phone the page’s own New chore button stays in the toolbar, so Add is the only floating button", async ({ page }) => {
  await setUpHome(page);
  await page.setViewportSize(PHONE);
  await page.getByRole("link", { name: "Chores" }).click();

  await expect(page.getByRole("button", { name: "New chore" })).not.toHaveCSS("position", "fixed");
});
