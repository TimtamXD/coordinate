import { emailFor, expect, PASSWORD, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import type { Page } from "@playwright/test";

const GROK_RETURN = "https://grok.com/oauth/callback";
const CHALLENGE = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
const VERIFIER = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";

async function grokRegisters(page: Page, returnAddress = GROK_RETURN): Promise<string> {
  const reply = await page.request.post("/oauth/register", { data: { client_name: "Grok", redirect_uris: [returnAddress] } });
  return (await reply.json()).client_id;
}

function signInLink(clientId: string, returnAddress = GROK_RETURN): string {
  const query = new URLSearchParams({ response_type: "code", client_id: clientId, redirect_uri: returnAddress, code_challenge: CHALLENGE, code_challenge_method: "S256", state: "grok-1" });
  return `/oauth/authorize?${query}`;
}

async function catchReturnToGrok(page: Page): Promise<() => URL> {
  let returned = "";
  await page.route("https://grok.com/**", async (route) => {
    returned = route.request().url();
    await route.fulfill({ body: "Back in Grok" });
  });
  return () => new URL(returned);
}

async function grokFinishesSignIn(page: Page, clientId: string, returnedTo: () => URL): Promise<string> {
  const code = returnedTo().searchParams.get("code") ?? "";
  const tokens = await page.request.post("/oauth/token", { form: { grant_type: "authorization_code", code, code_verifier: VERIFIER, client_id: clientId, redirect_uri: GROK_RETURN } });
  return (await tokens.json()).access_token;
}

function connectPanel(page: Page) {
  return page.getByRole("region", { name: "Connect your AI agent" });
}

function connectedApps(page: Page) {
  return connectPanel(page).getByRole("list", { name: "Connected apps" }).getByRole("listitem");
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
      await expect(connectedApps(page).filter({ hasText: "Grok" })).toContainText("grok.com");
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

  await connectPanel(page).getByRole("button", { name: "Disconnect Grok" }).click();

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
