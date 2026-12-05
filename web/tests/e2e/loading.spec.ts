import type { Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";

async function holdTodayBack(page: Page): Promise<() => void> {
  let release = () => undefined as void;
  const released = new Promise<void>((resolve) => (release = resolve));
  await page.route("**/api/today*", async (route) => {
    await released;
    await route.continue();
  });
  return release;
}

test("while Today loads, placeholders pulse and say what's happening, then the home appears", async ({ page }) => {
  await setUpHome(page);
  const letTodayThrough = await holdTodayBack(page);

  await page.reload();

  await expect(page.getByRole("status", { name: "Loading your home" })).toBeVisible();
  letTodayThrough();
  await expect(page.getByRole("region", { name: "What changed" })).toBeVisible();
  await expect(page.getByRole("status", { name: "Loading your home" })).toHaveCount(0);
});

test("if loading takes a while, it says Coordinate is waking up rather than looking stuck", async ({ page }) => {
  await setUpHome(page);
  await holdTodayBack(page);
  await page.clock.install();

  await page.reload();
  await expect(page.getByRole("status", { name: "Loading your home" })).toBeVisible();
  await page.clock.fastForward(7000);

  await expect(page.getByRole("status", { name: "Loading your home" })).toContainText("Still loading");
});

test("before the app itself arrives, the page already says it's opening your home", async ({ page }) => {
  await page.route("**/*.js", (route) => route.abort());

  await page.goto("/");

  await expect(page.getByText("Opening your home…")).toBeVisible();
});

test("the Today page asks for everything in one go", async ({ page }) => {
  await setUpHome(page);
  const asked: string[] = [];
  page.on("request", (request) => asked.push(new URL(request.url()).pathname));

  await page.reload();
  await expect(page.getByRole("region", { name: "What changed" })).toBeVisible();

  expect(asked.filter((path) => ["/api/notes", "/api/activity", "/api/shopping", "/api/items/attention", "/api/chores"].includes(path))).toEqual([]);
});
