import { emailFor, expect, PASSWORD, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

test("getting set up in one go: account and household on one screen, then your AI, then an invite", async ({ page, baseURL }) => {
  await walkFlow(page, "get-set-up", [
    async () => {
      await page.goto("/");
      await page.getByRole("link", { name: "Make an account" }).click();
      await expect(page.getByRole("heading", { name: "Set up Coordinate" })).toBeVisible();
      await page.getByLabel("Your name").fill("Tim");
      await page.getByLabel("Email").fill(emailFor("Tim"));
      await page.getByLabel("Password").fill(PASSWORD);
      await page.getByLabel("Name your household").fill("Our place");
    },
    async () => {
      await page.getByRole("button", { name: "Create account and household" }).click();
      await expect(page.getByRole("heading", { name: "Save your recovery code" })).toBeVisible();
      await page.getByLabel("I've saved it somewhere safe").check();
    },
    async () => {
      await page.getByRole("button", { name: "Continue" }).click();
      await expect(page.getByRole("heading", { name: "Connect your AI" })).toBeVisible();
      await expect(page.getByText(`${baseURL}/mcp`)).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Next" }).click();
      await expect(page.getByRole("heading", { name: "Invite the people you live with" })).toBeVisible();
      await expect(page.getByLabel("Join code")).toHaveText(/^\d{4} \d{4}$/);
    },
    async () => {
      await page.getByRole("button", { name: "Go to Our place" }).click();
      await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Our place");
    },
  ]);
});

test("leaving the household name blank lets you choose to start or join afterwards", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();
  await page.getByLabel("Your name").fill("Sam");
  await page.getByLabel("Email").fill(emailFor("Sam"));
  await page.getByLabel("Password").fill(PASSWORD);

  await page.getByRole("button", { name: "Create account" }).click();
  await page.getByLabel("I've saved it somewhere safe").check();
  await page.getByRole("button", { name: "Continue" }).click();

  await expect(page.getByRole("heading", { name: "Hi Sam. Where do you live?" })).toBeVisible();
});

test("on a wide screen the set-up form stays one column, like on a phone", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();

  const nameBox = await page.getByLabel("Your name").boundingBox();
  const emailBox = await page.getByLabel("Email").boundingBox();

  expect(emailBox?.x).toBe(nameBox?.x);
});

test("the join code to share is shown big enough to read out", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();
  await page.getByLabel("Your name").fill("Tim");
  await page.getByLabel("Email").fill(emailFor("Tim"));
  await page.getByLabel("Password").fill(PASSWORD);
  await page.getByLabel("Name your household").fill("Our place");
  await page.getByRole("button", { name: "Create account and household" }).click();
  await page.getByLabel("I've saved it somewhere safe").check();
  await page.getByRole("button", { name: "Continue" }).click();
  await page.getByRole("button", { name: "Next" }).click();

  await expect(page.getByLabel("Join code")).toHaveCSS("font-size", "28px");
});
