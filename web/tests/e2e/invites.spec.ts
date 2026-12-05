import { emailFor, expect, PASSWORD, personInNewBrowser, setUpHome, signUp, startHouseholdNamed, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import type { Page } from "@playwright/test";
import { SHARED_HOME_HOST } from "../../playwright.config";

const INVITE_LINK = /https?:\/\/\S+\/join#\d{8}/;
const INVITED_NOTE = "You've been invited to join a household. Make an account or sign in, then tap Join.";

// why: a plain-http address other than localhost has no real clipboard, and loopback addresses get no link
test.use({ baseURL: async ({ household }, use) => use(household.address.replace("localhost", SHARED_HOME_HOST)) });

async function useStandInClipboard(page: Page): Promise<void> {
  await page.addInitScript(() => {
    let copied = "";
    Object.defineProperty(navigator, "clipboard", { value: { writeText: async (text: string) => { copied = text; }, readText: async () => copied } });
  });
}

async function copiedInvite(page: Page): Promise<string> {
  await page.getByRole("button", { name: "Copy invite" }).click();
  return page.evaluate(() => navigator.clipboard.readText());
}

function linkIn(message: string): string {
  return message.match(INVITE_LINK)?.[0] ?? "";
}

async function startHomeAndCopyInvite(page: Page): Promise<string> {
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill("Home");
  await page.getByRole("button", { name: "Start household" }).click();
  return copiedInvite(page);
}

async function asSomeoneNew(page: Page): Promise<void> {
  await page.context().clearCookies();
  await page.evaluate(() => localStorage.clear());
}

test("inviting someone with a link: they sign up and the code is already filled in", async ({ page }) => {
  await useStandInClipboard(page);
  await signUp(page, "Alex");
  let invite = "";

  await walkFlow(page, "invite-with-a-link", [
    async () => {
      invite = await startHomeAndCopyInvite(page);
      expect(invite).toContain("Join “Home” on Coordinate");
      expect(invite).toMatch(INVITE_LINK);
    },
    async () => {
      await asSomeoneNew(page);
      await page.goto(linkIn(invite));
      await expect(page.getByText(INVITED_NOTE)).toBeVisible();
      await expect(page.getByRole("heading", { name: "Join your household" })).toBeVisible();
      await expect(page.getByLabel("Name your household")).toHaveCount(0);
    },
    async () => {
      await page.getByLabel("Your name").fill("Sam");
      await page.getByLabel("Email").fill(emailFor("Sam"));
      await page.getByLabel("Password").fill(PASSWORD);
      await page.getByRole("button", { name: "Create account and join" }).click();
      await page.getByLabel("I've saved it somewhere safe").check();
      await page.getByRole("button", { name: "Continue" }).click();
      await expect(page.getByRole("heading", { name: "Connect your AI" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Skip for now" }).click();
      await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Home");
    },
  ]);
});

test("someone already signed in who opens an invite link goes straight to Join with the code filled in", async ({ page, browser, baseURL }) => {
  await useStandInClipboard(page);
  await signUp(page, "Alex");
  const link = linkIn(await startHomeAndCopyInvite(page));
  const sam = await personInNewBrowser(browser, baseURL ?? "", "Sam");
  await startHouseholdNamed(sam, "Sam's flat");

  await sam.goto(link);

  await expect(sam.getByText("From your invite")).toBeVisible();
  await sam.getByRole("button", { name: "Join", exact: true }).click();
  await expect(sam.getByRole("heading", { name: "You're in Home" })).toBeVisible();
});

test("the invite can still be shared later from People & agents, and the code copied on its own", async ({ page }) => {
  await useStandInClipboard(page);
  const firstCode = await setUpHome(page, "Home");
  await page.getByRole("link", { name: "People & agents" }).click();
  await page.getByRole("button", { name: "New code…" }).click();
  await page.getByRole("button", { name: "Make new code" }).click();

  const invite = await copiedInvite(page);
  await page.getByRole("button", { name: "Copy code" }).click();
  const copiedCode = await page.evaluate(() => navigator.clipboard.readText());

  expect(invite).toContain(`/join#${copiedCode}`);
  expect(copiedCode).not.toBe(firstCode.replace(" ", ""));
});
