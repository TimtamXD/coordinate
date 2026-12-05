import { expect, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

test("a new home asks for its name and the first person, then shows an empty home page", async ({ page }) => {
  await walkFlow(page, "set-up-a-home", [
    async () => {
      await page.goto("/");
      await expect(page.getByRole("heading", { name: "Set up your home" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Name your home").fill("Our place");
      await page.getByLabel("Your name").fill("Alex");
    },
    async () => {
      await page.getByRole("button", { name: "Start" }).click();
      await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Our place");
      await expect(page.getByText("No chores yet")).toBeVisible();
    },
  ]);
});

test("setup will not start without your name", async ({ page }) => {
  await walkFlow(page, "setup-needs-your-name", [
    async () => {
      await page.goto("/");
      await page.getByLabel("Name your home").fill("Our place");
      await page.getByRole("button", { name: "Start" }).click();
    },
    async () => {
      await expect(page.getByRole("alert")).toContainText("Tell us your name");
    },
  ]);
});
