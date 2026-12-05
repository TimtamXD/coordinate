import { expect, test } from "./container-fixture";
import { setUpHome } from "../../e2e/household-fixture";

function householdMenu(page: import("@playwright/test").Page) {
  return page.getByRole("navigation", { name: "Main" });
}

test("on a bare Linux computer with nothing else installed, Coordinate starts and shows the dashboard", async ({ page }) => {
  await page.goto("/");

  await expect(page.getByRole("link", { name: "Make an account" })).toBeVisible();
});

test("someone can make an account and start a household on their own computer", async ({ page }) => {
  await setUpHome(page, "Our place");

  await expect(householdMenu(page)).toContainText("Our place");
});

test("the household and its sign-in are kept in the data folder, so a fresh copy of Coordinate picks them up", async ({ page, homeServer }) => {
  await setUpHome(page, "Our place");

  await homeServer.restarts();
  await page.reload();

  await expect(householdMenu(page)).toContainText("Our place");
});

test("the household survives Coordinate being stopped suddenly, like a power cut", async ({ page, homeServer }) => {
  await setUpHome(page, "Our place");

  await homeServer.losesPower();
  await page.reload();

  await expect(householdMenu(page)).toContainText("Our place");
});

test("other computers can't reach Coordinate unless sharing on the home network is turned on", async ({ startHomeServer }) => {
  const privateServer = await startHomeServer({ isSharedOnNetwork: false });

  await privateServer.hasStarted();
  const reached = await fetch(`${privateServer.address}/api/status`).then(() => true).catch(() => false);

  expect(reached).toBe(false);
});
