import { emailFor, expect, PASSWORD, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import type { Page } from "@playwright/test";
import { catchReturnToGrok, grokFinishesSignIn, grokRegisters, signInLink } from "./ai-app-fixture";

function connectPanel(page: Page) {
  return page.getByRole("region", { name: "Connect your AI agent" });
}

function agentsPanel(page: Page) {
  return page.getByRole("region", { name: "AI agents" });
}

function connectedApps(page: Page) {
  return agentsPanel(page).getByRole("listitem");
}

test("connecting an AI app: paste one address, sign in, press Allow, and it shows as connected", async ({ page, baseURL }) => {
  await setUpHome(page, "Our place");
  const returnedTo = await catchReturnToGrok(page);
  let clientId = "";

  await walkFlow(page, "connect-an-ai-app", [
    async () => {
      await page.getByRole("link", { name: "People & agents" }).click();
      await expect(connectPanel(page)).toContainText(`${baseURL}/mcp`);
      await expect(connectPanel(page).getByRole("button", { name: "Copy address" })).toBeVisible();
    },
    async () => {
      clientId = await grokRegisters(page);
      await page.goto(signInLink(clientId));
      await expect(page.getByRole("heading", { name: "Let Grok use Coordinate?" })).toBeVisible();
      await expect(page.getByText("grok.com", { exact: true })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Allow" }).click();
      await expect(page.getByText("Back in Grok")).toBeVisible();
      expect(returnedTo().searchParams.get("state")).toBe("grok-1");
      expect(await grokFinishesSignIn(page, clientId, returnedTo)).toBeTruthy();
    },
    async () => {
      await page.goto("/");
      await page.getByRole("link", { name: "People & agents" }).click();
      await expect(connectedApps(page).filter({ hasText: "Grok" })).toContainText("works for Alex");
    },
  ]);
});

test("disconnecting an app removes it from the list", async ({ page }) => {
  await setUpHome(page, "Our place");
  const returnedTo = await catchReturnToGrok(page);
  const clientId = await grokRegisters(page);
  await page.goto(signInLink(clientId));
  await page.getByRole("button", { name: "Allow" }).click();
  await expect(page.getByText("Back in Grok")).toBeVisible();
  await grokFinishesSignIn(page, clientId, returnedTo);
  await page.goto("/");
  await page.getByRole("link", { name: "People & agents" }).click();

  await agentsPanel(page).getByRole("button", { name: "Disconnect Grok" }).click();

  await expect(connectedApps(page)).toHaveCount(0);
});

test("someone signed out signs in first, then sees the Allow page", async ({ page }) => {
  await setUpHome(page, "Our place");
  const link = signInLink(await grokRegisters(page));
  await page.context().clearCookies();

  await page.goto(link);
  await page.getByLabel("Email").fill(emailFor("Alex"));
  await page.getByLabel("Password").fill(PASSWORD);
  await page.getByRole("button", { name: "Sign in" }).click();

  await expect(page.getByRole("heading", { name: "Let Grok use Coordinate?" })).toBeVisible();
});

test("pressing Cancel tells the app no", async ({ page }) => {
  await setUpHome(page, "Our place");
  const returnedTo = await catchReturnToGrok(page);
  await page.goto(signInLink(await grokRegisters(page)));

  await page.getByRole("button", { name: "Cancel" }).click();

  await expect(page.getByText("Back in Grok")).toBeVisible();
  expect(returnedTo().searchParams.get("error")).toBe("access_denied");
});

test("a link with a return address the app never registered is refused and goes nowhere", async ({ page }) => {
  await setUpHome(page, "Our place");
  const clientId = await grokRegisters(page);

  await page.goto(signInLink(clientId, "https://evil.example/steal"));

  await expect(page.getByText("This link isn't valid. Start again from your AI app.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Allow" })).toHaveCount(0);
});
