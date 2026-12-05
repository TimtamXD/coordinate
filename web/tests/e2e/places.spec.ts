import { expect, openAccountMenu, setUpHome, test } from "./household-fixture";

test("on a computer the sidebar uses the same place names as the phone", async ({ page }) => {
  await setUpHome(page);

  const sidebar = page.getByRole("navigation", { name: "Main" });

  await expect(sidebar.getByRole("link")).toHaveText(["Today", "Chores", "Fridge & house", "People & agents"]);
  await expect(page.getByRole("navigation", { name: "Places" })).toBeHidden();
});

test("on a computer the account menu holds feedback, your account and sign out", async ({ page }) => {
  await setUpHome(page);

  await openAccountMenu(page);
  const menu = page.getByRole("dialog", { name: "Alex" });

  await expect(menu.getByRole("link", { name: /Send feedback/ })).toBeVisible();
  await expect(menu.getByRole("link", { name: /Your account/ })).toBeVisible();
  await expect(menu.getByRole("button", { name: "Sign out" })).toBeVisible();
});

test("Your account in the account menu opens the account section of People & agents", async ({ page }) => {
  await setUpHome(page);

  await openAccountMenu(page);
  await page.getByRole("link", { name: /Your account/ }).click();

  await expect(page.getByRole("heading", { level: 1, name: "People & agents" })).toBeVisible();
  await expect(page.getByRole("region", { name: "Your account" })).toBeInViewport();
});

test("Your account in the account menu scrolls to it even when People & agents is already open", async ({ page }) => {
  await setUpHome(page);
  await page.setViewportSize({ width: 1280, height: 400 });
  await page.getByRole("link", { name: "People & agents" }).click();
  await expect(page.getByRole("region", { name: "Your account" })).not.toBeInViewport();

  await openAccountMenu(page);
  await page.getByRole("link", { name: /Your account/ }).click();

  await expect(page.getByRole("region", { name: "Your account" })).toBeInViewport();
});

test("panels have their soft tinted edge, not a black line", async ({ page }) => {
  await setUpHome(page);

  await expect(page.getByRole("region", { name: "Today’s chores" })).toHaveCSS("border-top-color", "rgb(220, 232, 250)");
});

test("the To buy tile is the same colour on Today and on Fridge & house", async ({ page }) => {
  await setUpHome(page);
  const toBuyTile = page.locator(".tile").filter({ hasText: "To buy" });
  const colourOnToday = await toBuyTile.evaluate((tile) => getComputedStyle(tile).backgroundColor);

  await page.getByRole("link", { name: "Fridge & house" }).click();

  await expect(toBuyTile).toHaveCSS("background-color", colourOnToday);
});
