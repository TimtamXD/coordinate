import { expect, setUpHome, test } from "./household-fixture";

test("a new home asks for its name and the first person, then shows the home page", async ({ page }) => {
  await setUpHome(page, "Our place", "Alex");

  await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Our place");
});

test("setup will not start without your name", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Name your home").fill("Our place");

  await page.getByRole("button", { name: "Start" }).click();

  await expect(page.getByRole("alert")).toContainText("Tell us your name");
});

test("an empty home invites you to add the first chore", async ({ page }) => {
  await setUpHome(page);

  await expect(page.getByText("No chores yet")).toBeVisible();
});
