import type { Page } from "@playwright/test";
import { expect, joinWithCode, personInNewBrowser, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const INBOX_ADDRESS = "**/api/notifications/inbox";

async function samJoinsAndAlexPings(page: Page, baseURL: string, browser: import("@playwright/test").Browser): Promise<Page> {
  const joinCode = await setUpHome(page);
  const samsPage = await personInNewBrowser(browser, baseURL, "Sam");
  await joinWithCode(samsPage, joinCode, "Our place");
  await page.getByRole("link", { name: /People/ }).first().click();
  await page.getByRole("button", { name: "Ping Sam" }).click();
  await page.getByLabel("What’s up?").fill("Take the bins out");
  await page.getByRole("button", { name: "Send ping" }).click();
  await expect(page.getByRole("status")).toContainText("Sent.");
  return samsPage;
}

test("the bell counts new notifications, the inbox lists them, and opening it clears the bell", async ({ page, browser, household }) => {
  const samsPage = await samJoinsAndAlexPings(page, household.address, browser);

  await walkFlow(samsPage, "see-your-notifications", [
    async () => {
      await samsPage.goto("/");
      await expect(samsPage.getByRole("link", { name: "Inbox, 1 new" })).toBeVisible();
    },
    async () => {
      await samsPage.getByRole("link", { name: "Inbox, 1 new" }).click();
      await expect(samsPage.getByRole("heading", { name: "Inbox", level: 1 })).toBeVisible();
      await expect(samsPage.getByRole("region", { name: "Today" })).toContainText("NewPing Alex");
      await expect(samsPage.getByRole("region", { name: "Today" })).toContainText("Take the bins out");
    },
    async () => {
      await samsPage.getByRole("button", { name: "Ping Alex back" }).click();
      await expect(samsPage.getByRole("dialog", { name: /Ping Alex/ })).toBeVisible();
      await samsPage.getByRole("button", { name: "Cancel" }).click();
    },
    async () => {
      await samsPage.getByRole("link", { name: /Today/ }).first().click();
      await expect(samsPage.getByRole("link", { name: "Inbox", exact: true })).toBeVisible();
      await expect(samsPage.getByRole("region", { name: "Pings for you" })).toHaveCount(0);
    },
  ]);
});

test("an empty inbox says what will show up there", async ({ page }) => {
  await setUpHome(page);

  await page.getByRole("link", { name: "Inbox", exact: true }).click();

  await expect(page.getByRole("region", { name: "Nothing here yet" })).toBeVisible();
});

test("an inbox that can't load offers to try again", async ({ page }) => {
  await setUpHome(page);
  await page.route(INBOX_ADDRESS, (route) => route.fulfill({ status: 500, body: "{}" }));

  await page.getByRole("link", { name: "Inbox", exact: true }).click();
  await expect(page.getByRole("region", { name: "Couldn’t load your inbox" })).toBeVisible();
  await page.unroute(INBOX_ADDRESS);
  await page.getByRole("button", { name: "Try again" }).click();

  await expect(page.getByRole("region", { name: "Nothing here yet" })).toBeVisible();
});
