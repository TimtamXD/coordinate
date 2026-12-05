import { emailFor, expect, PASSWORD, personInNewBrowser, setUpHome, startHouseholdNamed, test } from "./household-fixture";
import { catchReturnToGrok, grokRegisters, signInLink } from "./ai-app-fixture";
import { walkFlow } from "./flows/walkFlow";
import type { Page } from "@playwright/test";
import { SHARED_HOME_HOST } from "../../playwright.config";

const INVITE_LINK = /https?:\/\/\S+\/i\/[0-9a-f]{32}/;

// why: a plain-http address other than localhost has no real share sheet, and loopback addresses get no link
test.use({ baseURL: async ({ household }, use) => use(household.address.replace("localhost", SHARED_HOME_HOST)) });

async function useStandInShareSheet(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const shareSheet = { lastShared: "" };
    Object.defineProperty(window, "shareSheet", { value: shareSheet });
    Object.defineProperty(navigator, "share", { value: async ({ text }: { text: string }) => { shareSheet.lastShared = text; } });
  });
}

async function lastShared(page: Page): Promise<string> {
  return page.evaluate(() => (window as unknown as { shareSheet: { lastShared: string } }).shareSheet.lastShared);
}

function invitePanel(page: Page) {
  return page.getByRole("region", { name: "Invite someone" });
}

async function shareInvite(page: Page): Promise<string> {
  await page.getByRole("link", { name: "People & agents" }).click();
  await invitePanel(page).getByRole("button", { name: "Invite someone" }).click();
  return (await lastShared(page)).match(INVITE_LINK)?.[0] ?? "";
}

async function asSomeoneNew(page: Page): Promise<void> {
  await page.context().clearCookies();
  await page.evaluate(() => { localStorage.clear(); sessionStorage.clear(); });
}

async function makeAccount(page: Page, name: string, button: string): Promise<void> {
  await page.getByLabel("Your name").fill(name);
  await page.getByLabel("Email").fill(emailFor(name));
  await page.getByLabel("Password").fill(PASSWORD);
  await page.getByRole("button", { name: button }).click();
  await page.getByLabel("I've saved it somewhere safe").check();
  await page.getByRole("button", { name: "Continue" }).click();
}

test("inviting someone with one link: they tap it, make an account and they're in", async ({ page, browser, baseURL }) => {
  await useStandInShareSheet(page);
  await setUpHome(page, "Home");
  let link = "";

  await walkFlow(page, "invite-with-a-link", [
    async () => {
      await page.getByRole("link", { name: "People & agents" }).click();
      await expect(invitePanel(page).getByRole("button", { name: "Invite someone" })).toBeVisible();
      await expect(invitePanel(page)).toContainText("Link works until");
    },
    async () => {
      await invitePanel(page).getByRole("button", { name: "Invite someone" }).click();
      const shared = await lastShared(page);
      link = shared.match(INVITE_LINK)?.[0] ?? "";
      expect(shared).toContain("Join Home on Coordinate");
      expect(shared).toContain("Add the same link to it");
      expect(link).not.toBe("");
    },
    async () => {
      await asSomeoneNew(page);
      await page.goto(link);
      await expect(page.getByRole("heading", { name: "Join Home" })).toBeVisible();
      await expect(page.getByText("Alex invited you to Home (1 person).")).toBeVisible();
      await makeAccount(page, "Sam", "Create account and join");
      await expect(page.getByRole("heading", { name: "Connect your AI" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Skip for now" }).click();
      await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Home");
    },
    async () => {
      const jo = await personInNewBrowser(browser, baseURL ?? "", "Jo");
      await startHouseholdNamed(jo, "Jo's flat");
      await jo.goto(link);
      await expect(jo.getByRole("heading", { name: "Join Home?" })).toBeVisible();
      await jo.getByRole("button", { name: "Join Home" }).click();
      await expect(jo.getByRole("heading", { name: "You're in Home" })).toBeVisible();
    },
    async () => {
      const returnedTo = await catchReturnToGrok(page);
      await asSomeoneNew(page);
      const clientId = await grokRegisters(page);
      await page.goto(signInLink(clientId, undefined, link));
      await expect(page.getByRole("heading", { name: "Join Home" })).toBeVisible();
      await makeAccount(page, "Kim", "Create account and join");
      await expect(page.getByRole("heading", { name: "Let Grok use Home?" })).toBeVisible();
      await page.getByRole("button", { name: "Allow" }).click();
      await page.waitForURL("https://grok.com/**");
      expect(returnedTo().searchParams.get("code")).toBeTruthy();
    },
    async () => {
      await asSomeoneNew(page);
      await page.goto(link.replace(/[0-9a-f]{32}$/, "0".repeat(32)));
      await expect(page.getByRole("heading", { name: "This invite link isn't working" })).toBeVisible();
    },
  ]);
});

test("stopping the link: the old one stops working and the next share is a new link", async ({ page }) => {
  await useStandInShareSheet(page);
  await setUpHome(page, "Home");
  const firstLink = await shareInvite(page);

  await invitePanel(page).getByRole("button", { name: "Stop this link" }).click();
  await page.getByRole("button", { name: "Stop link" }).click();
  await invitePanel(page).getByRole("button", { name: "Invite someone" }).click();
  const nextLink = (await lastShared(page)).match(INVITE_LINK)?.[0] ?? "";
  await asSomeoneNew(page);
  await page.goto(firstLink);

  expect(nextLink).not.toBe(firstLink);
  await expect(page.getByRole("heading", { name: "This invite link isn't working" })).toBeVisible();
});

test("without a share sheet, Invite someone copies the message instead", async ({ page }) => {
  await page.addInitScript(() => {
    let copied = "";
    Object.defineProperty(navigator, "clipboard", { value: { writeText: async (text: string) => { copied = text; }, readText: async () => copied } });
  });
  await setUpHome(page, "Home");
  await page.getByRole("link", { name: "People & agents" }).click();

  await invitePanel(page).getByRole("button", { name: "Invite someone" }).click();

  await expect(page.getByText("Invite copied")).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toMatch(INVITE_LINK);
});

test("someone already signed in who adds the invite link to an AI app joins and allows it in one tap", async ({ page, browser, baseURL }) => {
  await useStandInShareSheet(page);
  await setUpHome(page, "Home");
  const link = await shareInvite(page);
  const jo = await personInNewBrowser(browser, baseURL ?? "", "Jo");
  await startHouseholdNamed(jo, "Jo's flat");
  const returnedTo = await catchReturnToGrok(jo);

  await jo.goto(signInLink(await grokRegisters(jo), undefined, link));
  await expect(jo.getByRole("heading", { name: "Let Grok use Home?" })).toBeVisible();
  await jo.getByRole("button", { name: "Join Home and allow" }).click();
  await jo.waitForURL("https://grok.com/**");

  expect(returnedTo().searchParams.get("code")).toBeTruthy();
});

test("an invite opened earlier doesn't take over connecting an AI app without one", async ({ page, browser, baseURL }) => {
  await useStandInShareSheet(page);
  await setUpHome(page, "Home");
  const link = await shareInvite(page);
  const jo = await personInNewBrowser(browser, baseURL ?? "", "Jo");
  await startHouseholdNamed(jo, "Jo's flat");
  await jo.goto(link);

  await jo.goto(signInLink(await grokRegisters(jo)));

  await expect(jo.getByRole("heading", { name: "Let Grok use Coordinate?" })).toBeVisible();
  await expect(jo.getByRole("button", { name: "Allow", exact: true })).toBeVisible();
});

test("adding your own household's invite link to an AI app just connects it there", async ({ page }) => {
  await useStandInShareSheet(page);
  await setUpHome(page, "Home");
  const link = await shareInvite(page);
  const returnedTo = await catchReturnToGrok(page);

  await page.goto(signInLink(await grokRegisters(page), undefined, link));
  await page.getByRole("button", { name: "Join Home and allow" }).click();
  await page.waitForURL("https://grok.com/**");

  expect(returnedTo().searchParams.get("code")).toBeTruthy();
});
