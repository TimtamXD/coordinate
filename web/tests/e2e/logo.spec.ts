import { expect, setUpHome, test } from "./household-fixture";

test("on a computer the Coordinate logo sits at the top of the sidebar", async ({ page }) => {
  await setUpHome(page);

  const sidebar = page.getByRole("navigation", { name: "Main" });

  await expect(sidebar.getByRole("img", { name: "Coordinate" })).toBeVisible();
});

test("the sign-in page greets you with the Coordinate logo", async ({ page }) => {
  await page.goto("/");

  await expect(page.getByRole("main").getByRole("img", { name: "Coordinate" })).toBeVisible();
});
